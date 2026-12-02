pub struct Playback {
    time: f64,
    playing: bool,
}

impl Playback {
    pub fn new() -> Self {
        Playback {
            time: 0.0,
            playing: false,
        }
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    pub fn seek(&mut self, time: f64, duration: f64) {
        self.time = time.clamp(0.0, duration.max(0.0));
    }

    pub fn toggle(&mut self, duration: f64) {
        if self.playing {
            self.playing = false;
        } else {
            if self.time >= duration {
                self.time = 0.0;
            }
            self.playing = true;
        }
    }

    pub fn advance(&mut self, dt: f64, duration: f64) {
        self.time += dt;
        if self.time >= duration {
            self.time = duration.max(0.0);
            self.playing = false;
        }
    }
}

#[cfg(test)]
mod tests;
