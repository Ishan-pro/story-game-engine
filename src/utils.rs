use macroquad::prelude::get_frame_time;

const SCREEN_WAIT_TIME:f32 = 2.0;

pub(crate) struct Typer {
    delay: f32,
    text: String,
    timer: f32,
    i: usize,
    pub(crate) current_text: String,
    pub(crate) completed: bool,
}

impl Typer {
    pub(crate) fn new(delay:f32, text:String) -> Self {
        let current_text = "".to_string();
        Self {
            delay,
            text,
            timer:0.0,
            i:0,
            current_text,
            completed:false
        }
    }
    pub(crate) fn write(&mut self) {
        let mut i = self.i;
        self.timer += get_frame_time();
        if i<self.text.len() && self.timer > self.delay  {
            i += 1;
            self.timer = 0.0;
        } else if i == self.text.len() && self.timer > SCREEN_WAIT_TIME {
            self.completed = true;
        }
        self.i = i;
        self.current_text = self.text[0..i].to_string();

    }
}
