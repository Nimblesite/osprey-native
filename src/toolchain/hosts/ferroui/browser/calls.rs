//! How the page runs the application ([NATIVE-SHM-DELIVERY]): its session owns the application's module,
//! answers its requests and holds its slices; this host draws each frame and hands it the person's events.

use std::cell::RefCell;
use std::rc::Rc;

use super::Host;
use crate::events::Touch;
use crate::frame::Frame;
use crate::rows::{self, Shown};

/// Takes one host event to the page's session.
pub type Sink = Box<dyn Fn(&Touch)>;

/// Where this host's events go.
#[derive(Default)]
pub(super) struct Asked {
    sink: RefCell<Option<Sink>>,
}

impl Host {
    /// Hands every later event to `sink`.
    pub fn deliver_to(&self, sink: Sink) {
        *self.asked.sink.borrow_mut() = Some(sink);
    }

    /// Sends one host event; the frame it draws comes back through `show`.
    pub fn send(self: &Rc<Self>, touch: Touch) {
        match self.asked.sink.borrow().as_ref() {
            Some(sink) => sink(&touch),
            None => self.diagnose(format!("an event of kind {} before the page listened", touch.kind)),
        }
    }

    /// Draws one frame of the application in the page's appearance.
    pub fn show(self: &Rc<Self>, frame: Result<Frame, String>, dark: bool) {
        self.dark.set(dark);
        self.settle(frame.and_then(|frame| rows::read(&frame)));
    }

    /// The page's session keeps the slices a frame wrote.
    pub(super) const fn keep_slices(&self, _shown: &Shown) {}

    /// The page's session answers the requests a frame made.
    pub(super) const fn hold_requests(&self, _shown: &Shown) {}

    /// Nothing waits here: see `hold_requests`.
    pub(super) const fn answer_pending(self: &Rc<Self>) {}
}
