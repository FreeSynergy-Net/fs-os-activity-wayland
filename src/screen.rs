//! `WaylandScreen`: the screen part over a portal.
//!
//! Pattern: Template Method (the contract's `grab`) - this type writes only `ways`, `now`, `consent_of` and `pixels_of`.
//! The portal is asked ONCE per take, in `consent_of`: its interactive dialog is the person's consent and its answer is the picture. The URI
//! waits in ONE slot until `grab` spends the proof and calls `pixels_of`, which takes it. The slot is reserved (`Asking`) under the lock
//! BEFORE the portal is asked, so two consents can never be in the dialog at once. While the slot asks, or a URI waits and its proof is still
//! alive, a second consent is refused (`Busy`); a URI whose proof has run out is dropped, never read.

use std::sync::{Mutex, MutexGuard, PoisonError};

use fs_core_os::sealed::Sealed;
use fs_core_os::{
    Answer, AwayReason, CONSENT_LIFETIME, ConsentKind, ConsentRequest, Pixels, Refusal,
    RefusedReason, ScreenPart, ScreenTarget, ScreenWays, Spent, away,
};
use fs_core_time::{BootId, Ticks};

use crate::picture::read_picture;
use crate::places::{Places, path_of_uri};
use crate::portal::{Portal, PortalError};

/// The boot clock of the node, asked at every look (the proof's expiry is read against it).
pub type Clock = Box<dyn Fn() -> Answer<(BootId, Ticks)> + Send + Sync>;

/// The picture the portal named and the time its proof runs out.
struct Waiting {
    uri: String,
    boot: BootId,
    until: Ticks,
}

impl Waiting {
    fn alive(&self, now: &(BootId, Ticks)) -> bool {
        self.boot == now.0 && now.1 <= self.until
    }
}

/// The one slot of the part.
enum Slot {
    /// Nothing asked, nothing waits.
    Free,
    /// The portal's dialog is open for one consent.
    Asking,
    /// The portal named a picture and the proof is out.
    Waiting(Waiting),
}

/// The screen part of the Linux family on Wayland.
pub struct WaylandScreen {
    portal: Box<dyn Portal>,
    clock: Clock,
    places: Places,
    slot: Mutex<Slot>,
}

/// Frees the slot again unless the answer was written (a cancel, an error or a panic of the portal call).
struct Reserved<'a> {
    slot: &'a Mutex<Slot>,
    written: bool,
}

impl Drop for Reserved<'_> {
    fn drop(&mut self) {
        if !self.written {
            *self.slot.lock().unwrap_or_else(PoisonError::into_inner) = Slot::Free;
        }
    }
}

impl WaylandScreen {
    /// The part over a portal, the node's boot clock and the places a picture may lie in.
    #[must_use]
    pub fn new(portal: Box<dyn Portal>, clock: Clock, places: Places) -> Self {
        Self {
            portal,
            clock,
            places,
            slot: Mutex::new(Slot::Free),
        }
    }

    fn slot(&self) -> MutexGuard<'_, Slot> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl std::fmt::Debug for WaylandScreen {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "WaylandScreen")
    }
}

impl Sealed for WaylandScreen {}

impl ScreenPart for WaylandScreen {
    fn ways(&self) -> Answer<ScreenWays> {
        if self.portal.available() {
            Ok(ScreenWays::new(false, true))
        } else {
            away(AwayReason::NoScreen)
        }
    }

    fn now(&self) -> Answer<(BootId, Ticks)> {
        (self.clock)()
    }

    fn consent_of(&self, request: &ConsentRequest) -> Answer<ConsentKind> {
        if !matches!(request.target, ScreenTarget::Screen(_)) {
            return away(AwayReason::NoScreen);
        }
        let now = self.now()?;
        {
            let mut slot = self.slot();
            let busy = match &*slot {
                Slot::Free => false,
                Slot::Asking => true,
                Slot::Waiting(waiting) => waiting.alive(&now),
            };
            if busy {
                return Err(Refusal::Refused(RefusedReason::Busy));
            }
            *slot = Slot::Asking;
        }
        let mut reserved = Reserved {
            slot: &self.slot,
            written: false,
        };
        match self.portal.screenshot() {
            Ok(uri) => {
                // The lifetime of the proof counts from the portal's answer, not from the start of the dialog: the contract makes the
                // proof after this call returns, on the clock read then.
                let answered = self.now()?;
                let until = answered
                    .1
                    .checked_add(CONSENT_LIFETIME)
                    .unwrap_or(answered.1);
                *self.slot() = Slot::Waiting(Waiting {
                    uri,
                    boot: answered.0,
                    until,
                });
                reserved.written = true;
                Ok(ConsentKind::SystemDialog)
            }
            Err(PortalError::Cancelled) => Err(Refusal::Refused(RefusedReason::NotTrusted)),
            Err(PortalError::NoPortal) => away(AwayReason::NoScreen),
            Err(PortalError::Failed) => Err(Refusal::Refused(RefusedReason::Unlookable)),
        }
    }

    fn pixels_of(&self, spent: &Spent) -> Answer<Pixels> {
        if !matches!(spent.target(), ScreenTarget::Screen(_)) {
            return away(AwayReason::NoScreen);
        }
        let now = self.now()?;
        let waiting = {
            let mut slot = self.slot();
            match std::mem::replace(&mut *slot, Slot::Free) {
                Slot::Waiting(waiting) => waiting,
                // A dialog is open for another consent (or nothing waits): the slot stays as it was.
                other => {
                    *slot = other;
                    return Err(Refusal::Refused(RefusedReason::WrongTake));
                }
            }
        };
        if !waiting.alive(&now) {
            return Err(Refusal::Refused(RefusedReason::Expired));
        }
        let Some(path) = path_of_uri(&waiting.uri) else {
            return Err(Refusal::Refused(RefusedReason::NotTrusted));
        };
        read_picture(&path, &self.places)
    }
}
