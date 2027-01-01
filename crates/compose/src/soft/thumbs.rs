use smooth_shapes::Rect;

pub struct Thumbs {
    wanted: Vec<(isize, Rect)>,
    shown: Vec<isize>,
}

impl Thumbs {
    pub fn new(_win: isize) -> Thumbs {
        Thumbs { wanted: Vec::new(), shown: Vec::new() }
    }

    pub fn healthy(&self) -> bool {
        true
    }

    pub fn shows(&self, list: &[(isize, Rect)]) -> bool {
        self.wanted == list
    }

    pub fn recover(&mut self) {
        self.clear();
    }

    pub fn show(&mut self, list: &[(isize, Rect)], _radius: f32) {
        self.wanted.clear();
        self.wanted.extend_from_slice(list);
        self.shown = list.iter().map(|(source, _)| *source).collect();
    }

    pub fn any(&self, list: &[(isize, Rect)]) -> bool {
        list.iter().any(|(source, _)| self.shown.contains(source))
    }

    pub fn clear(&mut self) {
        self.wanted.clear();
        self.shown.clear();
    }
}
