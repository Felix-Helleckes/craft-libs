use craft_captions::vtt::{parse, write};

fn cues(src: &str) -> Vec<(Option<String>, String)> {
    let d = parse(src).unwrap();
    assert!(d.warnings.is_empty(), "{:?}", d.warnings);
    let once = d.cues.iter().map(|c| (c.id.clone(), c.text.clone())).collect();
    assert_eq!(parse(&write(&d)).unwrap().cues, d.cues, "round trip of {src:?}");
    once
}

fn want(list: &[(Option<&str>, &str)]) -> Vec<(Option<String>, String)> {
    list.iter().map(|(i, t)| (i.map(str::to_string), t.to_string())).collect()
}

#[test]
fn no_blank_line_layouts() {
    for eol in ["\n", "\r\n"] {
        let f = |s: &str| cues(&s.replace('\n', eol));
        // An empty cue right before the next timing line.
        assert_eq!(f("WEBVTT\n\n00:01.000 --> 00:02.000\n00:02.000 --> 00:03.000\ntwo\n"), want(&[(None, ""), (None, "two")]));
        // Three in a row, the first with an identifier.
        assert_eq!(
            f("WEBVTT\n\na\n00:01.000 --> 00:02.000\none\n00:02.000 --> 00:03.000\ntwo\n00:03.000 --> 00:04.000\nthree\n"),
            want(&[(Some("a"), "one"), (None, "two"), (None, "three")])
        );
        // An identifier with no blank line before it: the standard leaves it in the text of the cue before.
        assert_eq!(f("WEBVTT\n\n00:01.000 --> 00:02.000\none\n2\n00:02.000 --> 00:03.000\ntwo\n"), want(&[(None, "one\n2"), (None, "two")]));
        // A blank line resets the state: identifiers still belong to their cue.
        assert_eq!(f("WEBVTT\n\n00:01.000 --> 00:02.000\none\n\n2\n00:02.000 --> 00:03.000\ntwo\n"), want(&[(None, "one"), (Some("2"), "two")]));
    }
    // A note stays a note between cues that touch.
    let d = parse("WEBVTT\n\n00:01.000 --> 00:02.000\none\n00:02.000 --> 00:03.000\ntwo\n\nNOTE x\ny\n\n00:03.000 --> 00:04.000\nthree\n").unwrap();
    assert_eq!((d.cues.len(), d.blocks), (3, vec!["NOTE x\ny".to_string()]));
}

#[test]
fn both_together() {
    for eol in ["\n", "\r\n"] {
        let f = |s: &str| cues(&s.replace('\n', eol));
        // YouTube's line of one space, and no blank line between the cues.
        assert_eq!(
            f(
                "WEBVTT\n\n00:01.000 --> 00:02.000\n \n[Music]\n00:02.000 --> 00:03.000\n \nso this is\n00:03.000 --> 00:04.000\nso this is\n \n00:04.000 --> 00:05.000\nend\n"
            ),
            want(&[(None, "[Music]"), (None, "so this is"), (None, "so this is"), (None, "end")])
        );
        // A line of spaces before an identifier, then a cue that touches.
        assert_eq!(
            f("WEBVTT\n\n00:01.000 --> 00:02.000\none\n \nb\n00:02.000 --> 00:03.000\ntwo\n00:03.000 --> 00:04.000\n \nthree\n"),
            want(&[(None, "one"), (Some("b"), "two"), (None, "three")])
        );
        // Only a line of spaces between two timing lines.
        assert_eq!(f("WEBVTT\n\n00:01.000 --> 00:02.000\n \n00:02.000 --> 00:03.000\ntwo\n"), want(&[(None, ""), (None, "two")]));
    }
}
