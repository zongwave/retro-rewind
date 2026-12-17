//! 【P268a】机器侧的 `printout` 读数：**从文字页现读「这一页此刻写着哪一对分数」**。
//!
//! # 为什么这一枚以前没有读数
//!
//! [`DomainSnapshot::printout`] 是 39 枚字段里唯一一枚**机器从不反驳**的：
//! `domain_export::snapshot` 一直交 `None`，理由写着「这份导出只读 RAM，而 40 列页面
//! 不在它映射的 RAM 状态里」。★那句话错在後半句——这一页**就是** RAM：
//! `$0400-$07FF` 的 960 个显示格，正是 `$6D8C` 印出去的东西本身。
//! RAM 里没有的只是「作者化这件事发生了」这个**事件**，不是这一对**值**。
//!
//! # 为什么页本身就是那一对（静态，三条）
//!
//! 1. **作者化调用点全程序唯一**：`$402C JSR $6D8C`（返回 `$402F`），listing 里
//!    `JSR/JMP $6D8C` 只此一处，且无间接转移；`$402C` 只能由 warm_init 到达，
//!    warm_init 只有开机 `$42D2` 与死亡 `$4204` 两个入口 ⇒ 一条命内不重印。
//! 2. **零页没有任何 latch**：`$6D8C` 对零页只写 `$76/$77/$78/$7C/$7D/$7E`，六枚全是
//!    公共 scratch（`STA $7C` 另有五处写者），`$7E` 还是**有损**的（只剩 high 的最高
//!    非零十进制位）⇒ 连 high 那一半都留不过一帧，别处读不到这一对。
//! 3. **打印之前择优已做完**（`$4020-$4029`），parked 时 RAM 里就是被印出去的那一对。
//!
//! # 读法（口径 A）与它的防线
//!
//! 页上「SCORE:」标签右边那一串、「HIGH SCORE:」右边那一串就是这一对十进制字形。
//! 标签的行/列**不抄数字**，从领域自己的 `$6D8C` 脚本表 [`TITLE_OPS`] 现查，脚本一改
//! 这里跟着动。两条防线让这个读数不肯撒谎：
//!
//! * **模板**：标签不在位、字段里出现非数字字形、字段宽度为 0 或超过四位数 ⇒ [`None`]
//!   （＝「这一页不是 `$6D8C` 作的」，而不是「读出一对错的」）；
//! * **前导零抑制**：`$7155` 抑制、`$7152 JMP $7160` 使末位必印 ⇒ 0 印一位 `0`、
//!   500 印三位 ⇒ 字段**不能按固定四列读**（读到 [`TITLE_CLEAR_GLYPH`] 为止），
//!   且合法字段除单枚 `0` 之外**不以 `0` 开头**——这一条也当模板用。
//!
//! [`DomainSnapshot::printout`]: sabotage_domain::DomainSnapshot::printout
//! [`None`]: Option::None

use sabotage_domain::{
    text_line_addr, Bcd16, Printout, TitleOp, DIGIT_GLYPH_OFFSET, DISPLAYED_CELLS, TEXT_COLS,
    TEXT_PAGE_BASE, TEXT_PAGE_SIZE, TEXT_ROWS, TITLE_CLEAR_GLYPH, TITLE_OPS,
};

/// Apple II 的显示字形 = ROM 字形 | 最高位。取回 ROM 字形就是取低七位。
const DISPLAYED_GLYPH_BIT: u8 = 0x80;
/// 一个显示格子里 ROM 字形所在的位置（[`DISPLAYED_GLYPH_BIT`] 的反面）。
const GLYPH_BITS: u8 = !DISPLAYED_GLYPH_BIT;

/// `$6DF1` 印的标签；行与列由 [`label_site`] 从 [`TITLE_OPS`] 现查。
const SCORE_LABEL: &[u8] = b"SCORE:";
/// `$6E0C` 印的标签。
const HIGH_SCORE_LABEL: &[u8] = b"HIGH SCORE:";

/// `$7131` 把 `$7C/$7D` 当四位 BCD 印 ⇒ 一个字段最多四个数字字形。
const MAX_PRINTED_DIGITS: usize = 4;

/// 文字页在 RAM 里的结束地址（不含）。
const TEXT_PAGE_END: usize = TEXT_PAGE_BASE as usize + TEXT_PAGE_SIZE;

/// 一行在显示序数组里的起点。
fn displayed_row_start(row: u8) -> usize {
    usize::from(row) * usize::from(TEXT_COLS)
}

/// 一格的显示序下标。
fn displayed_cell(row: u8, column: u8) -> usize {
    displayed_row_start(row) + usize::from(column)
}

/// 脚本里某条 `print_string` 的落点：行、列、以及它印的字节本身。
#[derive(Clone, Copy)]
pub(crate) struct LabelSite {
    pub(crate) row: u8,
    pub(crate) column: u8,
    pub(crate) glyphs: &'static [u8],
}

/// 从领域自己的 `$6D8C` 脚本表里查一条标签印在哪一行哪一列。
///
/// ★这里刻意不接受调用者给的坐标：标签的位置是脚本表的事实，抄一份数字进来就成了
/// 第二个真相源——脚本改了行/列，读数会静悄悄地去错的地方找数字。
fn label_site(label: &[u8]) -> LabelSite {
    let found: Vec<LabelSite> = TITLE_OPS
        .iter()
        .filter_map(|op| match *op {
            TitleOp::String { row, col, glyphs } if glyphs == label => Some(LabelSite {
                row,
                column: col,
                glyphs,
            }),
            _ => None,
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "「{}」在 `$6D8C` 的脚本表里应当恰好出现一次，实际 {found_len} 次",
        String::from_utf8_lossy(label),
        found_len = found.len()
    );
    found[0]
}

/// 【P268a】读数层看到的两个标签落点：证人要量字段**宽度**（前导零抑制的
/// 直接读数），就得知道从哪一列数起，而不能自己抄一份坐标。
pub(crate) fn score_label() -> LabelSite {
    label_site(SCORE_LABEL)
}

/// 高分标签的落点（与 [`score_label`] 同一来源）。
pub(crate) fn high_score_label() -> LabelSite {
    label_site(HIGH_SCORE_LABEL)
}

/// 标签右边第一个数字格落的列：`print_dec16` 接的是标签留下的光标。
pub(crate) fn field_start_column(site: &LabelSite) -> usize {
    let column = usize::from(site.column) + site.glyphs.len();
    assert!(
        column < usize::from(TEXT_COLS),
        "「{}」印到第 {} 列，右边已经没有位置放数字",
        String::from_utf8_lossy(site.glyphs),
        site.column
    );
    column
}

/// 页上的这一格是不是 ROM 那个字形的显示形态。
fn cell_shows(cell: u8, glyph: u8) -> bool {
    cell & GLYPH_BITS == glyph && cell & DISPLAYED_GLYPH_BIT != 0
}

/// 十进制数字字形在 ROM 字形表里连着占的格数（`'0'..'9'`）。
const DIGIT_GLYPH_COUNT: u8 = 10;

/// 这一格是不是一个十进制数字字形；是则给出数字本身。
fn digit_in_cell(cell: u8) -> Option<u8> {
    let glyph = cell & GLYPH_BITS;
    if glyph < DIGIT_GLYPH_OFFSET {
        return None;
    }
    let digit = glyph - DIGIT_GLYPH_OFFSET;
    (digit < DIGIT_GLYPH_COUNT).then_some(digit)
}

/// 从一行的某一列起读一个分数字段：读到 [`TITLE_CLEAR_GLYPH`] 为止。
///
/// 返回 `None` 的情形都是「这一页不是 `$6D8C` 印的」：字段空、字段超宽、夹着非数字
/// 字形、或者带着前导零（`$7155` 的抑制律排除那种形状）。
fn field_value(cells: &[u8; DISPLAYED_CELLS], row: u8, first_column: usize) -> Option<u16> {
    let mut digits: Vec<u8> = Vec::new();
    for column in first_column..first_column + MAX_PRINTED_DIGITS + 1 {
        if column >= usize::from(TEXT_COLS) {
            return None;
        }
        let cell = cells[displayed_cell(row, column as u8)];
        if cell == TITLE_CLEAR_GLYPH {
            break;
        }
        digits.push(digit_in_cell(cell)?);
    }
    if digits.is_empty() || digits.len() > MAX_PRINTED_DIGITS {
        return None;
    }
    if digits.len() > 1 && digits[0] == 0 {
        // `$7155` 抑制前导零，`$7152` 又保证末位必印 ⇒ 机器印不出 "0123" 这种字段。
        return None;
    }
    Some(
        digits
            .into_iter()
            .fold(0u16, |value, digit| value * 10 + u16::from(digit)),
    )
}

/// 文字页那 960 个显示格，按**显示序**（行 0 列 0 起）从 RAM 取出。
///
/// 行基址走 [`text_line_addr`]（`$71A3/$71A4` 那张行表），所以「第 40 列落进下一个
/// band」这种机器行为不会被这里的下标算错。
#[must_use]
pub fn displayed_cells_of_ram(ram: &[u8]) -> [u8; DISPLAYED_CELLS] {
    assert!(
        ram.len() >= TEXT_PAGE_END,
        "取文字页要一整页 RAM：至少 {TEXT_PAGE_END} 字节，拿到 {} 字节",
        ram.len()
    );
    let mut out = [0u8; DISPLAYED_CELLS];
    for row in 0..TEXT_ROWS {
        let base = usize::from(text_line_addr(row));
        let start = displayed_row_start(row);
        let width = usize::from(TEXT_COLS);
        out[start..start + width].copy_from_slice(&ram[base..base + width]);
    }
    out
}

/// 口径 A 的读数：这一页**此刻**写着哪一对分数；模板不符 ⇒ `None`。
///
/// 与领域那边的 `Some` 不同，这里没有任何「骑手知识」：答案只来自那 960 格，
/// 因此 boot 那一版和死亡重印的那一版都读得到，一条命里也读得到。
#[must_use]
pub fn printout_from_cells(cells: &[u8; DISPLAYED_CELLS]) -> Option<Printout> {
    // ★读数自己也走这两个取器：证人量字段宽度所用的坐标和读数用的坐标必须是
    // 同一个来源，否则「证人量的」和「读数读的」可能各自漂到别的地方。
    let score_site = score_label();
    let high_site = high_score_label();
    for site in [&score_site, &high_site] {
        for (offset, glyph) in site.glyphs.iter().enumerate() {
            let column = usize::from(site.column) + offset;
            if !cell_shows(cells[displayed_cell(site.row, column as u8)], *glyph) {
                return None;
            }
        }
    }
    let score = field_value(cells, score_site.row, field_start_column(&score_site))?;
    let high_score = field_value(cells, high_site.row, field_start_column(&high_site))?;
    Some(Printout {
        score: Bcd16::from_value(score),
        high_score: Bcd16::from_value(high_score),
    })
}

/// [`printout_from_cells`] 的 RAM 直读版：`domain_export::snapshot` 走这一条。
#[must_use]
pub fn printout_from_ram(ram: &[u8]) -> Option<Printout> {
    printout_from_cells(&displayed_cells_of_ram(ram))
}
