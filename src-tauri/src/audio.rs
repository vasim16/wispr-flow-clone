use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread;

pub struct AudioController {
    recording: Arc<AtomicBool>,
}

impl AudioController {
    pub fn new() -> Self {
        Self {
            recording: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start(&self) {
        if self.recording.swap(true, Ordering::SeqCst) {
            return;
        }

        let flag = self.recording.clone();

        thread::spawn(move || {
            println!("🎙️ Audio thread started");

            while flag.load(Ordering::SeqCst) {
                // capture audio here (cpal)
                std::thread::sleep(std::time::Duration::from_millis(50));
            }

            println!("🛑 Audio thread stopped");
        });
    }

    pub fn stop(&self) {
        self.recording.store(false, Ordering::SeqCst);
    }
}
