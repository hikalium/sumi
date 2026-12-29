//! 主語のない動詞の検査。「数える」のように誰かが行う動作を表す動詞の、文を続ける形 (「数え、」「数えて」) を、
//! その句 (文頭、直前の読点、括弧の始まりのどれかから動詞まで) に主語の助詞 (が、は、も) を置かずに書いた文
//! (「1 つの台帳で数え、OS の機構で強制する」) を検出する (2026-12-29 操作者の裁定「主語のない「数えて」は
//! 禁止」)。誰が数えるのかを読者が補うことになるので、主語を書くか、何がどうなるかを述べる文に組み直す。
//! 「〜を 1 件と数える。」「数えている」のように文を終える形と、「数えるとき」「数えてはならない」のような
//! 条件や規則の形は、規則や定義の文で主語を省く普通の書き方なので対象にしない。前の句の主語は引き継がない
//! (「スケジューラは台帳を読み、件数を数えて保存する」も検出する)。形態素解析と正規表現を使わず、字面の
//! リテラルで照合する。文の割り方と引用・コードの除外は src/negative.rs と共有する。
//!
//! 動詞の表 `VERBS` は、lamalium の文書で主語のない形を全て直してから足す。語を足すときは、その動詞の全ての
//! 出現を読み、主語のある形と名詞の形が通ることを検証する。
//!
//! 文書 (Markdown、HTML) にだけ適用する。Rust と Lean のコメントは、プログラムの動作を主語にした説明
//! (「入れ子は深さで数え、閉じた対だけを除外に使う」) が多いので、src/negative.rs の作業の報告の型と同じく外す。

use crate::mixed::Cell;
use crate::negative::{Sentence, sentences};

pub const FORMS: &str = "主語の助詞 (が、は、も) の無い句の「数え、」「数えて」";
pub const WRITE: &str = "誰が数えるのかを主語にして書く (例: 「スケジューラが 1 つの台帳で数え」) か、文を分けて「〜が数える。」で終える。主語を書けないなら、何がどうなるかを述べる文に組み直す";

pub fn render_line() -> String {
    format!(
        "{FORMS} -> {WRITE} | keep: 主語の助詞がある句 / 直前の句の末尾の主語 (「関門は、〜と数え」) / 文を終える形 (〜と数える。、数えている) / 条件と規則の形 (数えるとき、数えてはならない) / 「の」の後ろ (履歴からの数え) / 引用 / インラインコード / フェンス | note: 動作を表す動詞には主語を書く。誰が数えるのかを読者が補うことになる。Markdown と HTML にだけ適用する。"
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

/// 「数えて」の直後がこの字なら、文を終える形 (数えている、数えてある) か、規則や許可の形 (数えては
/// ならない、数えてもよい、数えてよい、数えてください) と読み、対象にしない。
const TE_NOT_CONNECTIVE: &[char] = &['い', 'あ', 'は', 'も', 'よ', 'く'];

/// 「が」の直前がこの字なら、逆接の「が」(だが、たが、残るが、無いが、ですが、ますが) と読む。
const GA_AFTER_PREDICATE: &[char] = &['だ', 'た', 'る', 'い', 'す'];
/// 「が」の直後がこの字なら、語の一部 (ながら、繋がり、下がった) と読む。
const GA_IN_WORD: &[char] = &['ら', 'り', 'っ'];
/// 「は」の直前がこれなら、主語の助詞でない (では、には、とは、ては、からは、までは、へは、もしくは、
/// または、あるいは)。
const WA_NOT_SUBJECT: &[&str] = &[
    "で",
    "に",
    "と",
    "て",
    "から",
    "まで",
    "へ",
    "もしく",
    "また",
    "あるい",
];
/// 「は」の直後がこの字なら、語の一部 (はじめに) と読む。
const WA_IN_WORD: &[char] = &['じ'];
/// 主語の助詞の直前に立つ、ひらがなで終わる名詞と代名詞。名詞の字 (漢字、カタカナ、英数字、コード) と
/// 同じに扱う。
const KANA_NOUNS: &[&str] = &[
    "これら",
    "それら",
    "彼ら",
    "たち",
    "あなた",
    "こと",
    "これ",
    "それ",
    "どれ",
    "こちら",
    "だれ",
];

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

/// `end` の直前が名詞 (名詞の字か、ひらがなで終わる名詞と代名詞) で終わるか。
fn noun_before(s: &[char], end: usize) -> bool {
    (end > 0 && is_noun_char(s[end - 1])) || KANA_NOUNS.iter().any(|w| ends_with(s, end, w))
}

/// `j` の字が主語の助詞か。語の一部 (ながら、はじめに) を先に除き、名詞の直後なら主語と読み、そうでなければ
/// 逆接や接続詞の形を除く。
fn marks_subject(s: &[char], j: usize) -> bool {
    let next = s.get(j + 1);
    match s[j] {
        'が' => {
            !next.is_some_and(|c| GA_IN_WORD.contains(c))
                && (noun_before(s, j) || !(j > 0 && GA_AFTER_PREDICATE.contains(&s[j - 1])))
        }
        'は' => {
            !next.is_some_and(|c| WA_IN_WORD.contains(c))
                && (noun_before(s, j) || !WA_NOT_SUBJECT.iter().any(|w| ends_with(s, j, w)))
        }
        'も' => noun_before(s, j),
        _ => false,
    }
}

/// 動詞の直前の句を左へ読み、句の始まりと、その句に主語の助詞があるかを返す。読点は、直前が名詞の字で
/// 終わる列挙 (「成功、失敗、中断を数えて」) なら区切りにしない。閉じた括弧の中は飛ばし、開いたままの
/// 括弧の始まりは区切りにする。主語の助詞は、括弧の外の字だけを見る。
fn clause_before(s: &[char], verb: usize) -> (usize, bool) {
    let mut depth = 0usize;
    let mut has_subject = false;
    let mut j = verb;
    while j > 0 {
        j -= 1;
        match s[j] {
            ')' | '）' => depth += 1,
            '(' | '（' => {
                if depth == 0 {
                    return (j + 1, has_subject);
                }
                depth -= 1;
            }
            '、' | ',' if depth == 0 && !(j > 0 && is_noun_char(s[j - 1])) => {
                return (j + 1, has_subject);
            }
            _ if depth == 0 && marks_subject(s, j) => has_subject = true,
            _ => {}
        }
    }
    (0, has_subject)
}

/// `i` から始まる動詞の、主語のない句の範囲 (句の始まりと、動詞の終わり) を返す。
fn agentless_at(s: &[char], i: usize) -> Option<(usize, usize)> {
    let verb = VERBS.iter().find(|v| starts_with(s, i, v))?;
    let end = i + verb.chars().count();
    if *verb == "数えて" && s.get(end).is_some_and(|c| TE_NOT_CONNECTIVE.contains(c)) {
        return None;
    }
    // 「履歴からの数え、」の名詞
    if i > 0 && s[i - 1] == 'の' {
        return None;
    }
    let (start, has_subject) = clause_before(s, i);
    if has_subject {
        return None;
    }
    // 「関門は、観測を 1 件と数え」のように、主語の直後に読点を置いた形
    if start >= 2 && matches!(s[start - 1], '、' | ',') && marks_subject(s, start - 2) {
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

    fn flagged(bodies: &[&str]) {
        for body in bodies {
            assert_eq!(excerpts(body).len(), 1, "{body}");
        }
    }

    fn passed(bodies: &[&str]) {
        for body in bodies {
            assert!(excerpts(body).is_empty(), "{body}");
        }
    }

    #[test]
    fn flags_the_connective_verb_whose_clause_has_no_subject() {
        assert_eq!(
            excerpts("上限は宣言から導き、1 つの台帳で数え、OS の機構で強制する。"),
            ["1つの台帳で数え、"]
        );
        assert_eq!(excerpts("終了を先に数えて並べる。"), ["終了を先に数えて"]);
        assert_eq!(excerpts("`FAIL` を 1 件数えて止める。"), ["を1件数えて"]);
        flagged(&[
            "台帳で数え,OS の機構で強制する。",
            "スケジューラは台帳を読み、件数を数えて保存する。",
            "ここでは 1 件と数えて残す。",
            "台帳でも 1 件と数えて残す。",
            "はじめに件数を数えて並べる。",
            "または 1 件と数えて残す。",
            "あるいは 1 件と数えて残す。",
            "遅れたが、1 件と数えて残す。",
            "遅れるが、1 件と数えて残す。",
            "差分は無いが、1 件と数えて残す。",
            "遅れますが、1 件と数えて残す。",
            "見ながら 1 件と数えて残す。",
            "繋がりを数えて並べる。",
            "下がった回数を数えて並べる。",
            "関門が見る (件数を数えて残す)。",
        ]);
    }

    #[test]
    fn passes_a_clause_with_a_subject() {
        passed(&[
            "スケジューラが 1 つの台帳で数え、OS の機構で強制する。",
            "関門は観測を 1 件と数え、同じ容量表に載せる。",
            "関門は、観測を 1 件と数えて載せる。",
            "関門が、観測を 1 件と数えて載せる。",
            "これが、1 件と数えて残す。",
            "関門は,観測を 1 件と数えて載せる。",
            "`TaskGate.errorCount` が数え、前回より減ったかを決める。",
            "ハーネスも数えて名前で出す。",
            "runner も数えて名前で出す。",
            "`host check` も数えて名前で出す。",
            "これらは 1 件と数えて残す。",
            "あなたが件数を数えて報告する。",
            "私たちも件数を数えて報告する。",
            "こちらも件数を数えて報告する。",
            "そのことは 1 件と数えて残す。",
            "関門は成功、失敗、中断を数えて出す。",
            "関門は (観測ごとに) 1 件と数えて残す。",
            "関門は 3 種 (成功、失敗、中断) を数えて出す。",
        ]);
    }

    #[test]
    fn passes_sentence_final_nominal_and_quoted_forms() {
        passed(&[
            "同時刻の終了と開始は終了を先に数える。",
            "両面を数えると 1 回の露出を 2 回数えることになる。",
            "使用量を 1 つの台帳で数えている。",
            "失敗を 2 回と数えてはならない。",
            "失敗を 1 件と数えてもよい。",
            "件数を数えてください。",
            "履歴からの数え、文面、記録がコアにある。",
            "無変更編集を数えない。",
            "「1 つの台帳で数え、」は避ける。",
            "`数えて` は識別子である。",
        ]);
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
