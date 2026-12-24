use super::{next_grapheme_len, previous_grapheme_len};

fn forward_lens(text: &str) -> Vec<usize> {
    let mut lens = Vec::new();
    let mut offset = 0;
    loop {
        match next_grapheme_len(text.chars().skip(offset)) {
            0 => return lens,
            len => {
                lens.push(len);
                offset += len;
            }
        }
    }
}

fn backward_lens(text: &str) -> Vec<usize> {
    let mut lens = Vec::new();
    let mut offset = 0;
    loop {
        match previous_grapheme_len(text.chars().rev().skip(offset)) {
            0 => {
                lens.reverse();
                return lens;
            }
            len => {
                lens.push(len);
                offset += len;
            }
        }
    }
}

#[test]
fn thai_marks_stay_with_their_consonant() {
    for (text, expected) in [
        ("พี่", vec![3]),
        ("น้ำ", vec![3]),
        ("กำ", vec![2]),
        ("ปั๊ม", vec![3, 1]),
        ("ผู้ใหญ่", vec![3, 1, 1, 2]),
        ("ญี่ปุ่น", vec![3, 3, 1]),
        ("เก่a", vec![1, 2, 1]),
    ] {
        assert_eq!(forward_lens(text), expected, "forwards through {text}");
        assert_eq!(backward_lens(text), expected, "backwards through {text}");
    }
}

#[test]
fn ascii_moves_one_char_at_a_time() {
    assert_eq!(forward_lens("ab\n"), vec![1, 1, 1]);
    assert_eq!(backward_lens("ab\n"), vec![1, 1, 1]);
}

#[test]
fn long_mark_runs_are_bounded() {
    let text = format!("a{}", "\u{0301}".repeat(1000));
    assert_eq!(next_grapheme_len(text.chars()), 64);
    assert_eq!(previous_grapheme_len(text.chars().rev()), 64);
}
