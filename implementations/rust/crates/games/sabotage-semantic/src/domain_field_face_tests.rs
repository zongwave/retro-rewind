//! 【P265a】**字段面这把尺**：门槛⑤那句「无完整 `Game::tick()` 长程逐帧差分」里，
//! 真正能量、又能钉住的部分是**覆盖**——[`DomainSnapshot`](sabotage_domain::DomainSnapshot)
//! 每公开一枚字段，整帧差分 [`diff_fields`](crate::domain_tick_frame_tests::diff_fields)
//! 里就必须点它的名字；漏一枚不是「少比一个字段」，是**下一位接手的人从账上看不出来少比了**。
//!
//! 这把尺不数代码行、也不手抄清单：它把两份**源码现采**下来对着读——
//! * `sabotage-domain/src/state.rs` 里 `DomainSnapshot` 的 `pub` 字段全集；
//! * 本 crate `domain_tick_frame_tests.rs` 里 `diff_fields` 那一段函数体真正点到的名字。
//!
//! 于是「新加字段忘了进尺子」与「尺子还在比一个早已改名的字段」两个方向都会红。
//! 现采口径（P265a 那天）：**39** 枚公开字段，`diff_fields` 逐枚点名——31 枚走
//! `cmp_scalar!`，`printout` 与 `sound_pair` 各有一条自己的口径注释（前者机器侧导不出、
//! 后者的 `Debug` 形状会骗过分歧行的分类器），六枚记录数组各走一遍逐槽循环。
//! ★顺带把这条尺立项时要否证的那句记在这儿：台账此前写「字段面只比了 31/39」——
//! 那个 31 是 `cmp_scalar!` 的**个数**，不是覆盖度，数尺子的人把另外两种写法漏掉了。

/// 域侧导出的完整局面（数据契约，不是模拟器快照）。
const STATE_RS: &str = include_str!("../../sabotage-domain/src/state.rs");
/// 逐帧对账用的那台字段尺的**源码**（含它自己那两条口径注释）。
const CENSUS_RS: &str = include_str!("domain_tick_frame_tests.rs");

/// 只认标识符字符。
fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// 现采 `DomainSnapshot` 的 `pub` 字段名，按源码顺序（切片都挂在 `STATE_RS` 上，`'static`）。
/// 【P265a】活跃度账（`domain_bomb_draw_kill_ride_tests`）也从这一份现采名单起算，
pub(crate) fn exported_fields() -> Vec<&'static str> {
    let head = "pub struct DomainSnapshot {";
    let start = STATE_RS
        .find(head)
        .expect("DomainSnapshot 是导出的数据契约；改名等于换契约，这把尺要跟着改");
    let rest = &STATE_RS[start + head.len()..];
    let end = rest.find("\n}").expect("DomainSnapshot 的结构体没有收尾？");
    let mut names: Vec<&'static str> = Vec::new();
    for line in rest[..end].lines() {
        let Some(tail) = line.trim_start().strip_prefix("pub ") else {
            continue;
        };
        let Some(colon) = tail.find(':') else {
            continue;
        };
        let after = tail[..colon]
            .trim_start_matches(|c| !is_ident_char(c))
            .trim_end();
        let cut = after.find(|c| !is_ident_char(c)).unwrap_or(after.len());
        let name = &after[..cut];
        assert!(!name.is_empty(), "读不出的字段声明：{line}");
        assert!(!names.contains(&name), "同一枚字段出现了两次名字：{name}");
        names.push(name);
    }
    names
}

/// `diff_fields` 的函数体（大括号配对现采，行号怎么挪都不会错位）。
fn diff_fields_body() -> &'static str {
    let head = "pub(crate) fn diff_fields";
    let start = CENSUS_RS
        .find(head)
        .expect("逐帧对账的字段尺 diff_fields 必须还在这个文件里");
    let open = CENSUS_RS[start..]
        .find('{')
        .expect("diff_fields 没有函数体？");
    let mut depth = 0usize;
    for (offset, ch) in CENSUS_RS[start + open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &CENSUS_RS[start + open..start + open + offset + 1];
                }
            }
            _ => {}
        }
    }
    panic!("diff_fields 的大括号没有配对");
}

/// 把一段源码压掉空白再扫，取出 `domain.X` / `machine.X` / `cmp_scalar!(X)` 点到的名字。
/// 压空白是为了【P265a】那次现采踩到的形状：`domain` 与 `.shrapnel` 被 `cargo fmt` 拆到
/// 两行，按行扫会漏掉整枚数组字段。
fn names_in(text: &str) -> Vec<String> {
    let packed: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut found: Vec<String> = Vec::new();
    for prefix in ["domain.", "machine.", "cmp_scalar!("] {
        let mut at = 0usize;
        while let Some(hit) = packed[at..].find(prefix) {
            let from = at + hit + prefix.len();
            let cut = packed[from..]
                .find(|c| !is_ident_char(c))
                .unwrap_or(packed.len() - from);
            let name = &packed[from..from + cut];
            at = from;
            if !name.is_empty() && !found.iter().any(|seen| seen == name) {
                found.push(name.to_string());
            }
        }
    }
    found
}

/// 【P265a】字段面这把尺：**每一枚公开字段都要在逐帧差分的源码里点名**，
/// 尺子里也不许留着一个公开字段里已经不存在的名字。
#[test]
fn p265a_the_frame_census_names_every_exported_field() {
    let fields = exported_fields();
    let named = names_in(diff_fields_body());
    println!(
        "P265a 现采 DomainSnapshot 公开字段 {} 枚 = {:?}",
        fields.len(),
        fields
    );
    println!("P265a diff_fields 点名 {} 个 = {:?}", named.len(), named);
    let missing: Vec<&str> = fields
        .iter()
        .copied()
        .filter(|f| !named.iter().any(|n| n.as_str() == *f))
        .collect();
    assert!(
        missing.is_empty(),
        "★门槛⑤的字段面漏人了：这 {} 枚公开字段在 diff_fields 里没有名字 {missing:?}。\
         加字段的人要么把它接进逐帧差分，要么在 diff_fields 里写下**为什么**不能比。",
        missing.len()
    );
    let stale: Vec<&str> = named
        .iter()
        .map(String::as_str)
        .filter(|n| !fields.contains(n))
        .collect();
    assert!(
        stale.is_empty(),
        "★diff_fields 还在比 {stale:?}，可 DomainSnapshot 已经没有这一枚字段：\
         尺子上留一条永远比不到的账，比少一条更坏。"
    );
}
