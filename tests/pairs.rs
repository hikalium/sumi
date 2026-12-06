//! 操作者が判断した不自然な文章と自然な文章の対を、1 つずつバイナリにかけて検査する。
//! 不自然な文章 (`B:`) は 1 件以上検出し、自然な文章 (`A:`) は検出 0 件であることを求める。

use std::io::Write;
use std::process::{Command, Stdio};

/// 文章を Markdown として検査し、検出結果の行を返す。
fn hits(text: &str) -> Vec<String> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sumi"))
        .arg("--check-only")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("sumi を起動できること");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(format!("{}\n", text.replace("\\n", "\n")).as_bytes())
        .expect("stdin へ書けること");
    let out = child.wait_with_output().expect("終了を待てること");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn pairs() {
    let mut wrong = Vec::new();
    let mut count = 0;
    let mut before: Option<&str> = None;
    for line in include_str!("pairs/pairs.txt").lines() {
        if let Some(b) = line.strip_prefix("B: ") {
            assert!(before.is_none(), "B: の後に A: が無い: {b}");
            before = Some(b);
        } else if let Some(a) = line.strip_prefix("A: ") {
            let b = before.take().expect("A: の前に B: があること");
            if hits(b).is_empty() {
                wrong.push(format!("見逃し: {b}"));
            }
            let h = hits(a);
            if !h.is_empty() {
                wrong.push(format!("誤検知: {a} -> {}", h.join(" / ")));
            }
            count += 1;
        }
    }
    assert!(before.is_none(), "最後の B: に A: が無い");
    assert!(count > 0, "対が 1 つ以上あること");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
