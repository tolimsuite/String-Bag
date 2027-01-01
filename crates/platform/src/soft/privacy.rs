use crate::Post;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct InUse {
    pub microphone: Vec<String>,
    pub camera: Vec<String>,
}

pub fn boot() -> u64 {
    0
}

pub fn shared() -> bool {
    false
}

pub fn watch(post: Post<InUse>) {
    post(InUse::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_and_microphone_use_is_reported_empty() {
        let (tx, rx) = std::sync::mpsc::channel();
        watch(std::sync::Arc::new(move |in_use: InUse| {
            let _ = tx.send(in_use);
        }));
        assert_eq!(rx.try_recv(), Ok(InUse::default()));
        assert_eq!(boot(), 0);
        assert!(!shared());
    }
}
