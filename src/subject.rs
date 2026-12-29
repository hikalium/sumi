//! 主語のない動詞の検査。「数える」のように誰かが行う動作を表す動詞の、文を続ける形 (「数え、」「数えて」) を、
//! その句 (文頭、直前の読点、括弧の始まりのどれかから動詞まで) に主語の助詞 (が、は、も) を置かずに書いた文
//! (「1 つの台帳で数え、OS の機構で強制する」) を検出する (2026-12-29 操作者の裁定「主語のない「数えて」は
//! 禁止」)。主語が無いと誰が数えるのかを読者が補うことになるので、主語を書くか、何がどうなるかを述べる文に組み直す。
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
        "{FORMS} -> {WRITE} | keep: 主語の助詞がある句 / 直前の句の末尾の主語 (「関門は、〜と数え」) / 文を終える形 (〜と数える。、数えている) / 条件と規則の形 (数えるとき、数えてはならない) / 「の」の後ろ (履歴からの数え) / 引用 / インラインコード / フェンス | note: 動作を表す動詞には主語を書く。主語が無いと、誰が数えるのかを読者が補うことになる。Markdown と HTML にだけ適用する。"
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

/// 「数えて」の直後がこれなら、文を終える形か補助の形 (数えている、数えており、数えておく、数えてある、
/// 数えてしまう) か、規則や許可の形 (数えてはならない、数えてもよい、数えてよい、数えてください) と読み、
/// 対象にしない。「い」「お」「あ」は、それで始まる補助動詞の全ての活用形を 1 字で受ける。
const TE_NOT_CONNECTIVE: &[&str] = &[
    "い",
    "お",
    "あ",
    "は",
    "も",
    "よい",
    "良い",
    "ください",
    "下さい",
    "しま",
];

/// 「が」の直前がこの字なら、逆接の「が」(だが、たが、残るが、無いが、ですが、ますが、書くが、違うが) と読む。
const GA_AFTER_PREDICATE: &[char] = &[
    'だ', 'た', 'る', 'い', 'す', 'く', 'ぐ', 'つ', 'ぬ', 'ぶ', 'む', 'う',
];
/// 「が」の直後がこの字なら、語の一部 (ながら、繋がり、下がる、下がれば、下がった) と読む。
const GA_IN_WORD: &[char] = &['ら', 'り', 'る', 'れ', 'っ'];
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
/// 「は」の直後がこの字なら、語の一部 (はじめに、はみ出す、はっきり) と読む。
const WA_IN_WORD: &[char] = &['じ', 'み', 'っ'];
/// 主語の助詞の直前に来る、ひらがなで終わる名詞と代名詞。名詞の字 (漢字、カタカナ、英数字、コード) と
/// 同様に扱う。送り仮名で終わる名詞 (取り消し、振る舞い) は、動詞の連用形と字面で区別できないので、
/// ここに挙げたものだけを名詞と読む。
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
    "取り消し",
    "やり直し",
    "呼び出し",
    "振る舞い",
    "扱い",
    "違い",
    "多く",
    "仕組み",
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

/// `close` の閉じ括弧と対になる開き括弧の位置。対が無ければ None。
fn matching_open(s: &[char], close: usize) -> Option<usize> {
    let mut depth = 0usize;
    for j in (0..close).rev() {
        match s[j] {
            ')' | '）' => depth += 1,
            '(' | '（' if depth == 0 => return Some(j),
            '(' | '（' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// `end` の直前が名詞 (名詞の字か、ひらがなで終わる名詞と代名詞) で終わるか。閉じ括弧 (「関門 (親) も」) は、
/// 対の開き括弧の前の字で判定する。
fn noun_before(s: &[char], end: usize) -> bool {
    if end == 0 {
        return false;
    }
    if matches!(s[end - 1], ')' | '）') {
        return matching_open(s, end - 1).is_some_and(|open| noun_before(s, open));
    }
    // 「1 つが」の助数詞は数字の直後だけを名詞と読む
    let counter = ends_with(s, end, "つ") && end >= 2 && s[end - 2].is_ascii_digit();
    is_noun_char(s[end - 1]) || counter || KANA_NOUNS.iter().any(|w| ends_with(s, end, w))
}

/// 名詞の列挙の区切りと、句の区切りの両方になる字。助詞と読点と括弧の始まりである。
const SEGMENT_END: &[char] = &[
    'が', 'は', 'を', 'に', 'で', 'と', 'も', 'の', 'へ', '、', ',', '(', '（',
];

/// 名詞の列挙の中で項目をつなぐ語。裸の名詞の判定の前に除く。
const ENUM_JOINERS: &[&str] = &[
    "および",
    "及び",
    "または",
    "又は",
    "あるいは",
    "もしくは",
    "そして",
    "など",
];

/// 読点の前に置いて句を作る名詞 (「の場合、」「一方、」「完了次第、」)。この語で終わる部分は、漢字だけでも
/// 列挙の項目と読まない。
const CLAUSE_NOUN_TAILS: &[&str] = &["場合", "一方", "次第"];
/// 部分の全体がこの語のときだけ、句を作る名詞と読む (「結果、」は句を作り、「検査結果、」は項目になる)。
const CLAUSE_NOUN_WHOLE: &[&str] = &["結果"];
/// ひらがなの直後 (「た後、」「る間、」「の時、」) か、1 字だけで句を作る漢字。「期間」「午前」「起動時」の
/// ように漢字に続くときは普通の名詞と読む。
const CLAUSE_NOUN_CHARS: &[char] = &['時', '後', '前', '中', '間', '際'];

/// `seg` から、括弧の注記と、項目をつなぐ語を除いた字。
fn plain_text(seg: &[char]) -> String {
    let mut plain = String::new();
    let mut depth = 0usize;
    for &c in seg {
        match c {
            '(' | '（' => depth += 1,
            ')' | '）' => depth = depth.saturating_sub(1),
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    for w in ENUM_JOINERS {
        if plain.contains(w) {
            plain = plain.replace(w, "");
        }
    }
    plain
}

/// `plain` が裸の名詞 (名詞の字だけの列か、ひらがなで終わる名詞の 1 語) か。
fn bare_noun(plain: &str) -> bool {
    !plain.is_empty() && (plain.chars().all(is_noun_char) || KANA_NOUNS.contains(&plain))
}

/// `plain` が、読点の前で句を作る名詞 (場合、一方、た後、の時) か。
fn clause_noun(plain: &str) -> bool {
    if CLAUSE_NOUN_WHOLE.contains(&plain) || CLAUSE_NOUN_TAILS.iter().any(|w| plain.ends_with(w)) {
        return true;
    }
    let mut chars = plain.chars().rev();
    match (chars.next(), chars.next()) {
        (Some(last), prev) if CLAUSE_NOUN_CHARS.contains(&last) => {
            prev.is_none_or(|p| ('\u{3041}'..='\u{309f}').contains(&p))
        }
        _ => false,
    }
}
/// `j` の読点が名詞の列挙の読点 (「成功、失敗、中断を数えて」) か。前後の、助詞か読点か括弧の始まりまでの
/// 部分がどちらも裸の名詞で、前の部分が句を作る名詞 (場合、完了後) でないなら列挙と読む。対のある括弧は
/// 注記として飛ばし、読点の直後の「または」などの語は
/// 除いてから見る。「台帳を参照、件数を数え」のサ変の名詞の中止形は、字面では列挙と区別できないので列挙と読む。
fn enumerates(s: &[char], j: usize) -> bool {
    // 左の部分の始まり。対のある閉じ括弧は注記として飛ばし、括弧の外の区切りで止める
    let mut left = j;
    while left > 0 {
        match s[left - 1] {
            ')' | '）' => match matching_open(s, left - 1) {
                Some(open) => left = open,
                None => left -= 1,
            },
            c if SEGMENT_END.contains(&c) => break,
            _ => left -= 1,
        }
    }
    // 読点の直後の「または」のような、項目をつなぐ語は飛ばしてから右の部分を切る
    let from = ENUM_JOINERS
        .iter()
        .find(|w| starts_with(s, j + 1, w))
        .map_or(j + 1, |w| j + 1 + w.chars().count());
    let mut right = from;
    while right < s.len() {
        match s[right] {
            '(' | '（' => match matching_close(s, right) {
                Some(close) => right = close + 1,
                None => break,
            },
            c if SEGMENT_END.contains(&c) => break,
            _ => right += 1,
        }
    }
    let before = plain_text(&s[left..j]);
    bare_noun(&before) && !clause_noun(&before) && bare_noun(&plain_text(&s[from..right]))
}

/// `open` の開き括弧と対になる閉じ括弧の位置。対が無ければ None。
fn matching_close(s: &[char], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (j, c) in s.iter().enumerate().skip(open + 1) {
        match c {
            '(' | '（' => depth += 1,
            ')' | '）' if depth == 0 => return Some(j),
            ')' | '）' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// 動詞の直前の句を左へ読み、句の始まりと、その句に主語の助詞があるかを返す。名詞の列挙の読点は区切りに
/// しない。閉じた括弧の中は飛ばし、開いたままの括弧の始まりは区切りにする。主語の助詞は、括弧の外の字だけを
/// 見る。
fn clause_before(s: &[char], verb: usize) -> (usize, bool) {
    let mut depth = 0usize;
    let mut has_subject = false;
    let mut j = verb;
    while j > 0 {
        j -= 1;
        match s[j] {
            ')' | '）' if matching_open(s, j).is_some() => depth += 1,
            '(' | '（' => {
                if depth == 0 {
                    return (j + 1, has_subject);
                }
                depth -= 1;
            }
            '、' | ',' if depth == 0 && !enumerates(s, j) => {
                return (j + 1, has_subject);
            }
            _ if depth == 0 && marks_subject(s, j) => has_subject = true,
            _ => {}
        }
    }
    (0, has_subject)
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

/// `i` から始まる動詞の、主語のない句の範囲 (句の始まりと、動詞の終わり) を返す。
fn agentless_at(s: &[char], i: usize) -> Option<(usize, usize)> {
    let verb = VERBS.iter().find(|v| starts_with(s, i, v))?;
    let end = i + verb.chars().count();
    if *verb == "数えて" && TE_NOT_CONNECTIVE.iter().any(|w| starts_with(s, end, w)) {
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
            "失敗が起きた場合、件数を数えて残す。",
            "起動が終わった後、件数を数えて残す。",
            "起動の後、件数を数えて残す。",
            "実行の間、件数を数えて残す。",
            "後、件数を数えて残す。",
            "失敗が続く間、件数を数え、上限と比べる。",
            "一方、件数を数えて残す。",
            "関門は見る一方、件数を数えて残す。",
            "状態が failed の場合、件数を数えて残す。",
            "上限が 3 件の場合、件数を数えて残す。",
            "起動が失敗の時、件数を数えて残す。",
            "起動が完了次第、件数を数えて残す。",
            "検査の結果、件数を数えて残す。",
            "件数を数えてから、上限と比べる。",
        ]);
    }

    #[test]
    fn does_not_read_other_particles_as_subjects() {
        flagged(&[
            "ここでは 1 件と数えて残す。",
            "台帳には 1 件と数えて残す。",
            "台帳とは 1 件と数えて残す。",
            "見ては 1 件と数えて残す。",
            "台帳からは 1 件と数えて残す。",
            "台帳までは 1 件と数えて残す。",
            "台帳へは 1 件と数えて残す。",
            "もしくは 1 件と数えて残す。",
            "または 1 件と数えて残す。",
            "あるいは 1 件と数えて残す。",
            "はじめに件数を数えて並べる。",
            "はみ出した行を数えて並べる。",
            "件数をはっきり数えて並べる。",
            "台帳でも 1 件と数えて残す。",
            "静かだが、1 件と数えて残す。",
            "遅れたが、1 件と数えて残す。",
            "遅れるが、1 件と数えて残す。",
            "差分は無いが、1 件と数えて残す。",
            "遅れますが、1 件と数えて残す。",
            "仕様には書くが、1 件と数えて残す。",
            "見ながら 1 件と数えて残す。",
            "繋がりを数えて並べる。",
            "繋がる数を数えて並べる。",
            "下がれば回数を数えて並べる。",
            "下がった回数を数えて並べる。",
            "関門が見る (件数を数えて残す)。",
            "関門が見る（件数を数えて残す）。",
        ]);
    }

    #[test]
    fn passes_a_clause_with_a_subject() {
        passed(&[
            "スケジューラが 1 つの台帳で数え、OS の機構で強制する。",
            "関門は観測を 1 件と数え、同じ容量表に載せる。",
            "関門は、観測を 1 件と数えて載せる。",
            "関門が、観測を 1 件と数えて載せる。",
            "関門も、観測を 1 件と数えて載せる。",
            "関門は,観測を 1 件と数えて載せる。",
            "これが、1 件と数えて残す。",
            "`TaskGate.errorCount` が数え、前回より減ったかを決める。",
            "ハーネスも数えて名前で出す。",
            "runner も数えて名前で出す。",
            "`host check` も数えて名前で出す。",
            "関門 (親) も数えて残す。",
            "これらは 1 件と数えて残す。",
            "あなたが件数を数えて報告する。",
            "私たちも件数を数えて報告する。",
            "こちらも件数を数えて報告する。",
            "そのことは 1 件と数えて残す。",
            "取り消しも数えて残す。",
            "振る舞いが件数を数えて残す。",
            "もう 1 つが件数を数えて残す。",
            "多くが件数を数えて残す。",
            "この仕組みも件数を数えて残す。",
            "操作者が押した回数を数え、上限と比べる。",
        ]);
    }

    #[test]
    fn passes_enumerations_and_parentheses_before_the_verb() {
        passed(&[
            "関門は成功、失敗、中断を数えて出す。",
            "関門は成功 (0)、失敗 (1)、中断 (2) を数えて出す。",
            "関門は開始、取り消し、やり直しを数えて出す。",
            "関門は件数、回数を数えて出す。",
            "関門は期間、回数を数えて出す。",
            "関門は期間、時間、回数を数えて出す。",
            "関門は名前、件数を数えて出す。",
            "関門は検査結果、件数を数えて出す。",
            "関門は午前、午後を数えて出す。",
            "関門は事前、事後を数えて出す。",
            "関門は日時、件数を数えて出す。",
            "関門は起動時、終了時を数えて出す。",
            "関門は回数、期間を数えて出す。",
            "関門は件数、結果を数えて出す。",
            "関門は成功、失敗、あるいは中断を数えて出す。",
            "関門は成功、失敗、そして中断を数えて出す。",
            "関門は成功、失敗、および中断を数えて出す。",
            "関門は成功、失敗、または中断を数えて出す。",
            "関門は成功、失敗及び中断を数えて出す。",
            "関門は成功、失敗などを数えて出す。",
            "関門は (観測ごとに) 1 件と数えて残す。",
            "関門は（観測ごとに）1 件と数えて残す。",
            "関門は 3 種 (成功、失敗、中断) を数えて出す。",
            "関門は 1) 観測と 2) 記録を数えて出す。",
            "関門は成功 (0 で終わる)、失敗 (1 で終わる) を数えて出す。",
        ]);
    }

    #[test]
    fn passes_sentence_final_auxiliary_nominal_and_quoted_forms() {
        passed(&[
            "同時刻の終了と開始は終了を先に数える。",
            "両面を数えると 1 回の露出を 2 回数えることになる。",
            "使用量を 1 つの台帳で数えている。",
            "使用量を 1 つの台帳で数えており、上限と比べる。",
            "件数を数えていて、上限と比べる。",
            "件数を数えておく。",
            "件数を数えてある。",
            "件数を数えてしまう。",
            "失敗を 2 回と数えてはならない。",
            "失敗を 1 件と数えてもよい。",
            "失敗を 1 件と数えてよい。",
            "失敗を 1 件と数えて良い。",
            "件数を数えてください。",
            "件数を数えて下さい。",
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
