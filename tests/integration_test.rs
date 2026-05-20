use omniflash_sdk::{Error, OmniFlash, Task};

#[test]
fn missing_api_key_returns_error() {
    std::env::remove_var("OMNIFLASH_API_KEY");
    let result = OmniFlash::new(None);
    assert!(matches!(result, Err(Error::MissingApiKey)));
}

#[test]
fn task_helpers_work() {
    let task = Task {
        task_id: "abc".into(),
        task_status: Task::STATUS_SUCCESS,
        video_url: Some("https://x/y.mp4".into()),
        audio_url: Some("https://x/y.mp3".into()),
        ..Default::default()
    };
    assert!(task.is_done());
    assert_eq!(task.output_url(), Some("https://x/y.mp4"));
}

#[test]
fn audio_url_used_when_only_audio_present() {
    let task = Task {
        task_id: "abc".into(),
        task_status: Task::STATUS_SUCCESS,
        audio_url: Some("https://x/y.mp3".into()),
        ..Default::default()
    };
    assert_eq!(task.output_url(), Some("https://x/y.mp3"));
}

#[test]
fn queued_task_not_done() {
    let task = Task {
        task_id: "abc".into(),
        task_status: Task::STATUS_QUEUED,
        ..Default::default()
    };
    assert!(!task.is_done());
    assert_eq!(task.output_url(), None);
}
