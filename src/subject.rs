//! 主語のない動詞の検査。「数える」のように誰かが行う動作を表す動詞の、文を続ける形 (「数え、」「数えて」) を、
//! その句 (文頭か直前の読点から動詞まで) に主語の助詞 (が、は、も) を置かずに書いた文
//! (「1 つの台帳で数え、OS の機構で強制する」) を検出する (2026-12-29 操作者の裁定「主語のない「数えて」は
//! 禁止」)。誰が数えるのかを読者が補う必要があるので、主語を書くか、何がどうなるかを述べる文に組み直す。
//! 「〜を 1 件と数える。」のように文を終える形と、「数えるとき」「数えること」のような条件や名詞化は、
//! 規則や定義の文で主語を省く普通の書き方なので対象にしない。形態素解析と正規表現を使わず、字面の
//! リテラルで照合する。文の割り方と引用・コードの除外は src/negative.rs と共有する。
//!
//! 動詞の表 `VERBS` は、対象の文書群で主語のない形を全て直してから足す。語を足すときは、その動詞の全ての
//! 出現を読み、主語のある形と名詞の形が通ることを検証する。
//!
//! 文書 (Markdown、HTML) にだけ適用する。Rust と Lean のコメントは、プログラムが主語の説明
//! (「入れ子は深さで数え、閉じた対だけを除外に使う」) が多いので、src/negative.rs の作業の報告の型と同じく外す。

use crate::mixed::Cell;
use crate::negative::{Sentence, sentences};

pub const FORMS: &str = "主語の助詞 (が、は、も) の無い句の「数え、」「数えて」";
pub const WRITE: &str = "誰が数えるのかを主語にして書く (例: 「スケジューラが 1 つの台帳で数え」)。主語を書けないなら、何がどうなるかを述べる文に組み直す";

pub fn render_line() -> String {
    format!(
        "{FORMS} -> {WRITE} | keep: 主語の助詞がある句 / 直前の句の末尾の主語 (「関門は、〜と数え」) / 文を終える形 (〜と数える。) / 条件と名詞化 (数えるとき、数えること) / 「の」の後ろ (履歴からの数え) / 引用 / インラインコード / フェンス | note: 動作の語に主語を書く。Markdown と HTML にだけ適用する。"
    )
}

#[derive(Debug)]
pub struct Hit {
    pub line: usize,
    pub col: usize,
    pub excerpt: String,
}

impl Hit {
    pub fn render(&self) -> String {
        format!("{}:{}: 「{}」-> {WRITE}", self.line, self.col, self.excerpt)
    }
}

/// 動作主を要する動詞の、文を続ける形。連用中止形 (読点つき) と「て」の形である。
const VERBS: &[&str] = &["数え、", "数え,", "数えて"];

/// 句の始まり。読点と、括弧の始まりである。
const CLAUSE_START: &[char] = &['、', ',', '(', '（'];

fn starts_with(s: &[char], at: usize, lit: &str) -> bool {
    (at..).zip(lit.chars()).all(|(i, c)| s.get(i) == Some(&c))
}

fn ends_with(s: &[char], end: usize, lit: &str) -> bool {
    let n = lit.chars().count();
    end >= n && starts_with(s, end - n, lit)
}

fn is_noun_char(c: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&c)
        || ('\u{30a0}'..='\u{30ff}').contains(&c)
        || c.is_ascii_alphanumeric()
        || c == '\u{0}'
}

/// `j` の字が主語の助詞か。「ながら」「だが」「ですが」の「が」、「では」「には」「とは」「ては」「からは」
/// 「までは」「へは」「もしくは」の「は」は除く。「も」は名詞の直後だけを主語と読む。
fn marks_subject(s: &[char], j: usize) -> bool {
    match s[j] {
        'が' => {
            s.get(j + 1) != Some(&'ら')
                && !["だ", "た", "です", "ます"]
                    .iter()
                    .any(|w| ends_with(s, j, w))
        }
        'は' => !["で", "に", "と", "て", "から", "まで", "へ", "もしく"]
            .iter()
            .any(|w| ends_with(s, j, w)),
        'も' => j > 0 && is_noun_char(s[j - 1]),
        _ => false,
    }
}

/// `i` から始まる動詞の、主語のない句の範囲 (句の始まりと、動詞の終わり) を返す。
fn agentless_at(s: &[char], i: usize) -> Option<(usize, usize)> {
    let verb = VERBS.iter().find(|v| starts_with(s, i, v))?;
    let end = i + verb.chars().count();
    // 「履歴からの数え、」の名詞
    if i > 0 && s[i - 1] == 'の' {
        return None;
    }
    let start = s[..i]
        .iter()
        .rposition(|c| CLAUSE_START.contains(c))
        .map_or(0, |k| k + 1);
    if (start..i).any(|j| marks_subject(s, j)) {
        return None;
    }
    // 「関門は、観測を 1 件と数え」のように、主語の直後に読点を置いた形
    if start >= 2 && s[start - 1] == '、' && marks_subject(s, start - 2) {
        return None;
    }
    Some((start, end))
}

/// 本文の単位 (`mixed::prose_units` が作る) を検査する。位置は元の本文で返す。
pub fn scan_units(units: &[Vec<Cell>]) -> Vec<Hit> {
    let mut hits = Vec::new();
    for unit in units {
        for Sentence { chars, pos } in sentences(unit) {
            for (i, &(line, col)) in pos.iter().enumerate() {
                if let Some((a, b)) = agentless_at(&chars, i) {
                    hits.push(Hit {
                        line: line + 1,
                        col: col + 1,
                        // 引用とコードの印は除く
                        excerpt: chars[a..b].iter().filter(|c| **c != '\u{0}').collect(),
                    });
                }
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mixed::{Layout, prose_units};
    use crate::scan::Document;

    fn excerpts(body: &str) -> Vec<String> {
        scan_units(&prose_units(&Document::parse(body), &Layout::plain()))
            .into_iter()
            .map(|h| h.excerpt)
            .collect()
    }

    #[test]
    fn flags_the_connective_verb_whose_clause_has_no_subject() {
        assert_eq!(
            excerpts("上限は宣言から導き、1 つの台帳で数え、OS の機構で強制する。"),
            ["1つの台帳で数え、"]
        );
        assert_eq!(excerpts("終了を先に数えて並べる。"), ["終了を先に数えて"]);
        assert_eq!(excerpts("`FAIL` を 1 件数えて止める。"), ["を1件数えて"]);
    }

    #[test]
    fn passes_a_clause_with_a_subject() {
        for body in [
            "スケジューラが 1 つの台帳で数え、OS の機構で強制する。",
            "関門は観測を 1 件と数え、同じ容量表に載せる。",
            "関門は、観測を 1 件と数えて載せる。",
            "`TaskGate.errorCount` が数え、前回より減ったかを決める。",
            "ハーネスも数えて名前で出す。",
            "これらは 1 件と数えて残す。",
        ] {
            assert!(excerpts(body).is_empty(), "{body}");
        }
    }

    #[test]
    fn passes_sentence_final_nominal_and_quoted_forms() {
        for body in [
            "同時刻の終了と開始は終了を先に数える。",
            "両面を数えると 1 回の露出を 2 回数えることになる。",
            "履歴からの数え、文面、記録がコアにある。",
            "無変更編集を数えない。",
            "「1 つの台帳で数え、」は避ける。",
            "`数えて` は識別子である。",
        ] {
            assert!(excerpts(body).is_empty(), "{body}");
        }
    }

    #[test]
    fn does_not_read_conjunctive_particles_as_subjects() {
        assert_eq!(excerpts("ここでは 1 件と数えて残す。").len(), 1);
        assert_eq!(excerpts("遅れたが、1 件と数えて残す。").len(), 1);
    }

    #[test]
    fn reports_the_position_of_the_verb() {
        let hits = scan_units(&prose_units(
            &Document::parse("見出し\n\n終了を\n先に数えて並べる。"),
            &Layout::plain(),
        ));
        assert_eq!((hits[0].line, hits[0].col), (4, 3));
    }
}
