//! How a desktop host runs the application and answers its requests ([NATIVE-HOST-CAPABILITIES],
//! [NATIVE-SHM-EVENT]): the linked library is called in this process, and files, processes, audio and
//! pickers are this machine's own. The browser's are `browser/calls.rs`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use super::{deliver, Host, CURRENT};
use crate::adapters::picker::PickerBackend;
use crate::events::Touch;
use crate::ffi::{self, Library};
use crate::rows::{Ask, Shown};
use crate::{adapters, cabi, store};

/// The requests waiting for an answer, the processes still running and the window's file picker.
#[derive(Default)]
pub(super) struct Asked {
    pending: RefCell<Vec<Ask>>,
    runs: RefCell<Vec<RunJob>>,
    picker: RefCell<Option<Arc<dyn PickerBackend>>>,
    /// Whether the application is answering a call, so no event reaches it twice at once.
    calling: Cell<bool>,
    /// The events a test hears in the application's place, once it listens.
    #[cfg(all(test, not(app_dll)))]
    heard: RefCell<Option<Vec<Touch>>>,
}

impl Host {
    /// Draws the application's first frame for this window's appearance.
    pub fn open(self: &Rc<Self>, dark: bool) {
        self.dark.set(dark);
        let first = crate::home().and_then(|home| {
            Library::open(
                crate::now(),
                crate::local_offset(),
                std::env::consts::OS,
                &home,
                dark,
            )
        });
        self.settle(first);
    }

    /// Takes the events sent since the last call; from the first one, no event reaches the application.
    #[cfg(all(test, not(app_dll)))]
    pub(crate) fn listen(&self) -> Vec<Touch> {
        self.asked.heard.replace(Some(Vec::new())).unwrap_or_default()
    }

    /// Sends one host event, applies the frame it draws and answers what that frame asks.
    pub fn send(self: &Rc<Self>, touch: Touch) {
        #[cfg(all(test, not(app_dll)))]
        if let Some(heard) = self.asked.heard.borrow_mut().as_mut() {
            heard.push(touch);
            return;
        }
        if self.asked.calling.replace(true) {
            self.diagnose(format!("dropped a re-entrant event of kind {}", touch.kind));
            return;
        }
        let started = Instant::now();
        let next = Library::event(crate::now(), &touch);
        self.dispatch_ms.set(started.elapsed().as_secs_f64() * 1000.0);
        trace(&touch, self.dispatch_ms.get());
        self.asked.calling.set(false);
        self.settle(next);
        self.send_ms.set(started.elapsed().as_secs_f64() * 1000.0);
    }

    /// Holds the text the frame wrote for the application's later calls.
    pub(super) fn keep_slices(&self, shown: &Shown) {
        for (key, text) in shown.slices() {
            if let Err(problem) = ffi::put_slice(key, text) {
                self.diagnose(problem);
            }
        }
    }

    /// Holds the frame's requests until it is drawn.
    pub(super) fn hold_requests(&self, shown: &Shown) {
        self.asked.pending.borrow_mut().extend(shown.requests().cloned());
    }

    fn animate(self: &Rc<Self>, ask: &Ask) {
        let on = ask.flag(1);
        let was = self.animating.replace(on);
        self.send(Touch::completed(&ask.ticket, Ok(String::new())));
        if on && !was {
            if let Some(handler) = self.clock.borrow().as_ref() {
                handler(self);
            }
        }
    }

    /// Whether a process the application ran is still running: it is waiting on outside work, not stuck.
    pub fn running(&self) -> bool {
        !self.asked.runs.borrow().is_empty()
    }

    pub fn set_picker(&self, backend: Arc<dyn PickerBackend>) {
        *self.asked.picker.borrow_mut() = Some(backend);
    }

    pub(super) fn answer_pending(self: &Rc<Self>) {
        let asks = std::mem::take(&mut *self.asked.pending.borrow_mut());
        for ask in asks {
            match ask.kind() {
                "animate" => self.animate(&ask),
                "choose-file" | "choose-folder" | "save-file" => self.pick(ask),
                "reveal" => self.send(Touch::completed(&ask.ticket, adapters::picker::reveal(&ask))),
                #[cfg(feature = "desktop")]
                "run" if crate::self_test::requested().is_some() && !crate::launch::live_processes() => {
                    self.send(Touch::completed(&ask.ticket, Ok(crate::launch::QUIET_RUN.to_owned())));
                }
                "run" => self.run(ask),
                "host-call" if adapters::process_input::is_cancellable_run(&ask) => self.run(ask),
                "list-directories" | "read-texts" | "host-call" => background(ask),
                "cancel" => self.cancel(&ask),
                "store-read" | "store-write" | "store-list" | "store-delete" => {
                    self.send(store::completion(&ask));
                }
                kind => {
                    let problem = format!("unsupported capability {kind} ({})", ask.ticket);
                    self.diagnose(problem.clone());
                    self.send(Touch::completed(&ask.ticket, Err(problem)));
                }
            }
        }
    }

    fn run(self: &Rc<Self>, ask: Ask) {
        let mut runs = self.asked.runs.borrow_mut();
        let ticket = ask.ticket.clone();
        let cancelled = Arc::new(AtomicBool::new(false));
        let stop = cancelled.clone();
        let worker = std::thread::spawn(move || {
            let answer = if ask.kind() == "host-call" {
                adapters::process_input::answer_cancellable(&ask, &stop)
            } else {
                adapters::process::cancellable(&ask, &stop)
            };
            let _ = cabi::post(move || {
                if let Some(host) = CURRENT.with(|current| current.borrow().upgrade()) {
                    let mut jobs = host.asked.runs.borrow_mut();
                    let Some(index) = jobs.iter().position(|job| Arc::ptr_eq(&job.cancelled, &stop))
                    else {
                        return;
                    };
                    jobs.swap_remove(index);
                    drop(jobs);
                    if !stop.load(Ordering::Acquire) {
                        host.send(Touch::completed(&ask.ticket, answer));
                    }
                }
            });
        });
        runs.push(RunJob { ticket, cancelled, worker });
    }

    fn cancel(self: &Rc<Self>, ask: &Ask) {
        let result = adapters::text(ask, 1, "cancelled").map(|ticket| {
            for run in self.asked.runs.borrow().iter().filter(|run| run.ticket == ticket) {
                run.cancelled.store(true, Ordering::Release);
            }
            String::new()
        });
        self.send(Touch::completed(&ask.ticket, result));
    }

    fn pick(self: &Rc<Self>, ask: Ask) {
        let Some(backend) = self.asked.picker.borrow().clone() else {
            let err = format!("This surface has no window for {}.", ask.kind());
            self.send(Touch::completed(&ask.ticket, Err(err)));
            return;
        };
        std::thread::spawn(move || {
            let result = match ask.kind() {
                "choose-file" => adapters::picker::choose_with(backend.as_ref(), &ask),
                "choose-folder" => adapters::picker::choose_folder_with(backend.as_ref()),
                _ => adapters::picker::save_with(backend.as_ref(), &ask),
            };
            let _ = cabi::post(move || deliver(Touch::completed(&ask.ticket, result)));
        });
    }

    #[cfg(all(test, not(app_dll)))]
    pub(crate) fn set_calling_for_test(&self, on: bool) {
        self.asked.calling.set(on);
    }

    #[cfg(all(test, not(app_dll)))]
    pub(crate) fn answer_pending_for_test(self: &Rc<Self>) {
        self.answer_pending();
    }
}

fn background(ask: Ask) {
    std::thread::spawn(move || {
        let completion = adapters::completion(&ask);
        let _ = cabi::post(move || deliver(completion));
    });
}

fn trace(touch: &Touch, took: f64) {
    thread_local! {
        static ON: bool = std::env::var("OSPREY_NATIVE_TRACE").as_deref() == Ok("1");
    }
    if ON.with(|on| *on) {
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        eprintln!("trace {at} kind={} down={} ms={took:.1}", touch.kind, touch.down);
    }
}

struct RunJob {
    ticket: String,
    cancelled: Arc<AtomicBool>,
    worker: std::thread::JoinHandle<()>,
}

impl Drop for Host {
    fn drop(&mut self) {
        for job in self.asked.runs.get_mut().iter() {
            job.cancelled.store(true, Ordering::Release);
        }
        for job in self.asked.runs.get_mut().drain(..) {
            let _ = job.worker.join();
        }
    }
}
