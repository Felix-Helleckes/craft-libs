use craft_captions::{srt, vtt};

/// A line of one space, one line of text, then directly the next timing line.
#[test]
fn rv_gap_vtt() {
    let d = vtt::parse("WEBVTT\n\n00:01.000 --> 00:02.000\n \n[Music]\n00:02.000 --> 00:03.000\ntwo\n").unwrap();
    let got: Vec<_> = d.cues.iter().map(|c| (c.id.as_deref(), c.text.as_str())).collect();
    assert_eq!(got, [(None, "[Music]"), (None, "two")]);
}

#[test]
fn rv_gap_srt() {
    for second in ["", "2\n"] {
        let d = srt::parse(&format!("1\n00:00:01,000 --> 00:00:02,000\n \n[Music]\n{second}00:00:02,000 --> 00:00:03,000\ntwo\n")).unwrap();
        let got: Vec<_> = d.cues.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(got, ["[Music]", "two"], "{second:?}");
    }
}
