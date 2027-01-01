use std::env;
use std::fmt::Write as FmtWrite;
use std::io::{self, IsTerminal, Write};
use std::process;
use std::time::{Duration, Instant};

use crossterm::cursor::{Hide, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::style::ResetColor;
use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{execute, terminal::disable_raw_mode, terminal::enable_raw_mode};
use image::DynamicImage;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect, Size};
use ratatui::style::{Color, Style};
use ratatui::widgets::Paragraph;
use ratatui::Terminal;
use ratatui_image::picker::cap_parser::QueryStdioOptions;
use ratatui_image::picker::{Capability, Picker, ProtocolType};
use ratatui_image::protocol::kitty::StatefulKitty;
use ratatui_image::protocol::{StatefulProtocol, StatefulProtocolType};
use ratatui_image::{Resize, StatefulImage};

mod hexagram_texts;

const TAIJI_SYMBOL: char = '\u{262F}';

/// Represents one of the Eight Trigrams (Bagua).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Trigram {
    name: char,
    pinyin: &'static str,
    pinyin_tone: &'static str,
    symbol: char,
    nature: char,
    element: char,
    bits: [bool; 3],
}

impl Trigram {
    /// Returns the Unicode code point string (e.g. `U+2630`) for a character.
    fn code_point(ch: char) -> String {
        format!("U+{:04X}", ch as u32)
    }

    fn matches(&self, query: &str) -> bool {
        let q = query.trim();
        if q.is_empty() {
            return false;
        }
        let q_lower = q.to_ascii_lowercase();
        let sym_cp = Self::code_point(self.symbol).to_ascii_lowercase();
        let sym_hex = format!("{:04x}", self.symbol as u32);
        let name_cp = Self::code_point(self.name).to_ascii_lowercase();
        let nature_cp = Self::code_point(self.nature).to_ascii_lowercase();

        q == self.symbol.to_string()
            || q == self.name.to_string()
            || q == self.nature.to_string()
            || q_lower == self.pinyin
            || q_lower == sym_cp
            || q_lower == sym_hex
            || q_lower == name_cp
            || q_lower == nature_cp
    }
}

/// The Eight Trigrams in standard Bagua order.
const BAGUA: [Trigram; 8] = [
    Trigram {
        name: '\u{4E7E}',   // 乾
        pinyin: "qian",
        pinyin_tone: "qián",
        symbol: '\u{2630}', // ☰
        nature: '\u{5929}', // 天
        element: '金',
        bits: [true, true, true],
    },
    Trigram {
        name: '\u{5764}',   // 坤
        pinyin: "kun",
        pinyin_tone: "kūn",
        symbol: '\u{2637}', // ☷
        nature: '\u{5730}', // 地
        element: '土',
        bits: [false, false, false],
    },
    Trigram {
        name: '\u{9707}',   // 震
        pinyin: "zhen",
        pinyin_tone: "zhèn",
        symbol: '\u{2633}', // ☳
        nature: '\u{96F7}', // 雷
        element: '木',
        bits: [true, false, false],
    },
    Trigram {
        name: '\u{5DFD}',   // 巽
        pinyin: "xun",
        pinyin_tone: "xùn",
        symbol: '\u{2634}', // ☴
        nature: '\u{98CE}', // 风
        element: '木',
        bits: [false, true, true],
    },
    Trigram {
        name: '\u{574E}',   // 坎
        pinyin: "kan",
        pinyin_tone: "kǎn",
        symbol: '\u{2635}', // ☵
        nature: '\u{6C34}', // 水
        element: '水',
        bits: [false, true, false],
    },
    Trigram {
        name: '\u{79BB}',   // 离
        pinyin: "li",
        pinyin_tone: "lí",
        symbol: '\u{2632}', // ☲
        nature: '\u{706B}', // 火
        element: '火',
        bits: [true, false, true],
    },
    Trigram {
        name: '\u{826E}',   // 艮
        pinyin: "gen",
        pinyin_tone: "gèn",
        symbol: '\u{2636}', // ☶
        nature: '\u{5C71}', // 山
        element: '土',
        bits: [false, false, true],
    },
    Trigram {
        name: '\u{5151}',   // 兑
        pinyin: "dui",
        pinyin_tone: "duì",
        symbol: '\u{2631}', // ☱
        nature: '\u{6CFD}', // 泽
        element: '金',
        bits: [true, true, false],
    },
];

/// Hexagram names in the traditional King Wen order.
const HEXAGRAM_NAMES: [&str; 64] = [
    "乾", "坤", "屯", "蒙", "需", "訟", "師", "比",
    "小畜", "履", "泰", "否", "同人", "大有", "謙", "豫",
    "隨", "蠱", "臨", "觀", "噬嗑", "賁", "剝", "復",
    "无妄", "大畜", "頤", "大過", "坎", "離", "咸", "恆",
    "遯", "大壯", "晉", "明夷", "家人", "睽", "蹇", "解",
    "損", "益", "夬", "姤", "萃", "升", "困", "井",
    "革", "鼎", "震", "艮", "漸", "歸妹", "豐", "旅",
    "巽", "兌", "渙", "節", "中孚", "小過", "既濟", "未濟",
];

/// Fuxi Early Heaven (先天八卦) 3x3 grid layout, with Taiji at the center.
const XIANTIAN_GRID: [[Option<usize>; 3]; 3] = [
    [Some(7), Some(0), Some(3)], // 兑 乾 巽
    [Some(5), None, Some(4)],    // 离    坎
    [Some(2), Some(1), Some(6)], // 震 坤 艮
];

const XIANTIAN_RING: [usize; 8] = [0, 3, 4, 6, 1, 2, 5, 7];
const XIANTIAN_DIRECTIONS: [&str; 8] = [
    "正南", "西南", "正西", "西北", "正北", "东北", "正东", "东南",
];
const WENWANG_RING: [usize; 8] = [5, 1, 7, 0, 4, 6, 2, 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BaguaArrangement {
    Xiantian,
    Wenwang,
}

impl BaguaArrangement {
    fn ring(self) -> &'static [usize; 8] {
        match self {
            Self::Xiantian => &XIANTIAN_RING,
            Self::Wenwang => &WENWANG_RING,
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Xiantian => 0,
            Self::Wenwang => 1,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Xiantian => "☯ 伏羲先天八卦 · 太極流轉",
            Self::Wenwang => "☯ 文王后天八卦 · 太極流轉",
        }
    }

    fn toggle(self) -> Self {
        match self {
            Self::Xiantian => Self::Wenwang,
            Self::Wenwang => Self::Xiantian,
        }
    }
}

fn join_chars(chars: impl Iterator<Item = char>) -> String {
    chars
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_default(trigrams: &[Trigram]) -> String {
    let symbols = join_chars(trigrams.iter().map(|t| t.symbol));
    let names = join_chars(trigrams.iter().map(|t| t.name));
    let natures = join_chars(trigrams.iter().map(|t| t.nature));
    format!("{symbols}\n{names}\n{natures}")
}

fn format_symbols(trigrams: &[Trigram]) -> String {
    join_chars(trigrams.iter().map(|t| t.symbol))
}

fn format_hexagrams() -> String {
    (0..8)
        .map(|row| {
            (0..8)
                .map(|column| {
                    let index = row * 8 + column;
                    let symbol = char::from_u32(0x4DC0 + index as u32)
                        .expect("Yi Jing hexagram code point is valid")
                        .to_string();
                    let name = HEXAGRAM_NAMES[index];
                    let padding = " ".repeat(2 * (2 - name.chars().count()));
                    format!("{symbol} {name}{padding}")
                })
                .collect::<Vec<_>>()
                .join("  ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn hexagram_index_from_byte(byte: u8) -> usize {
    usize::from(byte & 0b0011_1111)
}

fn random_hexagram_index() -> Result<usize, String> {
    let mut random_byte = [0];
    getrandom::fill(&mut random_byte)
        .map_err(|err| format!("could not read from the operating system random source: {err}"))?;
    Ok(hexagram_index_from_byte(random_byte[0]))
}

fn format_hexagram_detail(index: usize) -> String {
    let symbol =
        char::from_u32(0x4DC0 + index as u32).expect("Yi Jing hexagram code point is valid");
    let text = &hexagram_texts::HEXAGRAM_TEXTS[index];
    let upper = BAGUA[text.upper_trigram];
    let lower = BAGUA[text.lower_trigram];
    let lines_with_xiang = text
        .lines
        .iter()
        .zip(text.xiaoxiang.iter())
        .map(|(line, xiang)| format!("{line}\n  《小象》：{xiang}"))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "第{}卦  {symbol} {}\n卦辞：{}\n卦象：上{}下{}（{}{} · {}{}）\n《彖》曰：{}\n《大象》曰：{}\n爻辞与《小象》：\n{}",
        index + 1,
        HEXAGRAM_NAMES[index],
        text.judgment.join(" "),
        upper.name,
        lower.name,
        upper.symbol,
        lower.symbol,
        upper.nature,
        lower.nature,
        text.tuan.join(" "),
        text.daxiang,
        lines_with_xiang,
    )
}

fn format_fortune(index: usize) -> String {
    format!("Random number: {index}\n{}", format_hexagram_detail(index))
}

/// Normalize simplified characters that differ from `HEXAGRAM_NAMES` for CLI lookup.
fn find_hexagram_index(query: &str) -> Option<usize> {
    let q = query.trim();
    if q.is_empty() {
        return None;
    }
    if let Ok(num) = q.parse::<usize>() {
        if (1..=64).contains(&num) {
            return Some(num - 1);
        }
    }
    if let Some(ch) = q.chars().next() {
        if q.chars().count() == 1 && (0x4DC0..=0x4DFF).contains(&(ch as u32)) {
            return Some((ch as u32 - 0x4DC0) as usize);
        }
    }
    let normalized = q
        .replace('讼', "訟")
        .replace('师', "師")
        .replace('谦', "謙")
        .replace('随', "隨")
        .replace('蛊', "蠱")
        .replace('临', "臨")
        .replace('观', "觀")
        .replace('贲', "賁")
        .replace('剥', "剝")
        .replace('复', "復")
        .replace('颐', "頤")
        .replace('过', "過")
        .replace('离', "離")
        .replace('恒', "恆")
        .replace('壮', "壯")
        .replace('晋', "晉")
        .replace('损', "損")
        .replace('渐', "漸")
        .replace('归', "歸")
        .replace('丰', "豐")
        .replace('兑', "兌")
        .replace('涣', "渙")
        .replace('节', "節")
        .replace('既', "既")
        .replace('济', "濟");
    HEXAGRAM_NAMES
        .iter()
        .position(|&name| name == q || name == normalized)
}

fn format_grid(trigrams: &[Trigram], symbols_only: bool, with_unicode: bool) -> String {
    if symbols_only && !with_unicode {
        return XIANTIAN_GRID
            .iter()
            .map(|row| {
                row.iter()
                    .map(|slot| match slot.map(|idx| BAGUA[idx]) {
                        Some(t) if trigrams.contains(&t) => t.symbol.to_string(),
                        Some(_) => " ".to_string(),
                        None => format!("{TAIJI_SYMBOL} "),
                    })
                    .collect::<Vec<_>>()
                    .join("  ")
                    .trim_end()
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n");
    }

    let col_sep = "    ";
    let empty_label = if with_unicode {
        " \u{3000} \u{3000}   "
    } else {
        "      "
    };
    let empty_symbol = if with_unicode { "         " } else { "      " };

    XIANTIAN_GRID
        .iter()
        .map(|row| {
            let mut label_cells = Vec::with_capacity(3);
            let mut symbol_cells = Vec::with_capacity(3);

            for slot in row {
                match slot.map(|idx| BAGUA[idx]) {
                    Some(t) if trigrams.contains(&t) => {
                        if with_unicode {
                            label_cells.push(format!(" {} {}   ", t.name, t.nature));
                            symbol_cells.push(format!(
                                "{} {}",
                                t.symbol,
                                Trigram::code_point(t.symbol)
                            ));
                        } else {
                            label_cells.push(format!("{}\u{3000}{}", t.name, t.nature));
                            symbol_cells.push(format!("  {}  ", t.symbol));
                        }
                    }
                    _ => {
                        label_cells.push(empty_label.to_string());
                        if slot.is_none() {
                            symbol_cells.push(if with_unicode {
                                format!(
                                    "{} {} ",
                                    TAIJI_SYMBOL,
                                    Trigram::code_point(TAIJI_SYMBOL)
                                )
                            } else {
                                format!("  {}   ", TAIJI_SYMBOL)
                            });
                        } else {
                            symbol_cells.push(empty_symbol.to_string());
                        }
                    }
                }
            }

            let label_line = label_cells.join(col_sep);
            let symbol_line = symbol_cells.join(col_sep);
            format!("{}\n{}", label_line.trim_end(), symbol_line.trim_end())
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn format_table(trigrams: &[Trigram], with_all_unicode: bool) -> String {
    let mut lines = Vec::with_capacity(trigrams.len() + 2);
    if with_all_unicode {
        lines.push("卦名\t符号\t自然意象\t符号编码\t卦名编码\t意象编码".to_string());
        for t in trigrams {
            lines.push(format!(
                "{} ({})\t{}\t{}\t{}\t{}\t{}",
                t.name,
                t.pinyin,
                t.symbol,
                t.nature,
                Trigram::code_point(t.symbol),
                Trigram::code_point(t.name),
                Trigram::code_point(t.nature),
            ));
        }
    } else {
        lines.push("卦名\t符号\t自然意象\tUnicode".to_string());
        for t in trigrams {
            lines.push(format!(
                "{}\t{}\t{}\t{}",
                t.name,
                t.symbol,
                t.nature,
                Trigram::code_point(t.symbol),
            ));
        }
    }
    lines.join("\n")
}

fn print_help() {
    println!(
        "\
bagua {} - Print Bagua (Eight Trigrams) symbols, names, and natural elements

USAGE:
    bagua [OPTIONS] [QUERY...]

OPTIONS:
    -g, --grid       Print the 3x3 Early Heaven grid with Taiji centered (default)
    -i, --interactive  Animate the compass; Tab switches Bagua arrangement
    -l, --line       Print in 3 horizontal lines (symbols, names, natural elements)
    -s, --symbols    Print the eight trigram symbols with Taiji centered
    -t, --table      Print a table of names, symbols, natural elements, and Unicode
    -u, --unicode    Print full Unicode code points (or symbol code points with -g)
    -H, --hexagrams  Print all 64 Unicode Yi Jing hexagrams and Chinese names in King Wen order
    -F, --fortune    Randomly select a hexagram and print its full Zhouyi text and commentaries
    -z, --zhouyi     Look up a hexagram by number (1-64), name (乾/既济), or symbol (䷀)
    -h, --help       Print help information
    -V, --version    Print version information

ARGS:
    [QUERY...]       Optional filter by trigram name (乾), nature (天), symbol (☰),
                     pinyin (qian), or Unicode code point (U+2630)",
        env!("CARGO_PKG_VERSION")
    );
}

#[derive(Default)]
struct CliOptions {
    grid: bool,
    interactive: bool,
    line: bool,
    symbols_only: bool,
    table: bool,
    unicode: bool,
    hexagrams: bool,
    fortune: bool,
    zhouyi: Option<String>,
    queries: Vec<String>,
}

fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Option<CliOptions>, String> {
    let mut opts = CliOptions::default();
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("bagua {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "-g" | "--grid" => opts.grid = true,
            "-i" | "--interactive" => opts.interactive = true,
            "-l" | "--line" => opts.line = true,
            "-s" | "--symbols" => opts.symbols_only = true,
            "-t" | "--table" => opts.table = true,
            "-u" | "--unicode" => opts.unicode = true,
            "-H" | "--hexagrams" => opts.hexagrams = true,
            "-F" | "--fortune" => opts.fortune = true,
            "-z" | "--zhouyi" => {
                let val = iter
                    .next()
                    .ok_or_else(|| format!("{arg} requires a hexagram number, name, or symbol"))?;
                opts.zhouyi = Some(val);
            }
            _ if arg.starts_with('-') => {
                return Err(format!("unknown option: {arg}\nTry 'bagua --help' for more information."));
            }
            _ => opts.queries.push(arg),
        }
    }

    Ok(Some(opts))
}

fn validate_interactive_options(opts: &CliOptions) -> Result<(), String> {
    if opts.interactive
        && (opts.grid
            || opts.line
            || opts.symbols_only
            || opts.table
            || opts.unicode
            || opts.hexagrams
            || opts.fortune
            || opts.zhouyi.is_some()
            || !opts.queries.is_empty())
    {
        return Err("--interactive cannot be combined with other options or queries".to_string());
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let Some(opts) = parse_args(env::args().skip(1))? else {
        return Ok(());
    };

    validate_interactive_options(&opts)?;
    if opts.interactive {
        return run_interactive().map_err(|err| format!("interactive mode failed: {err}"));
    }

    if let Some(ref z_query) = opts.zhouyi {
        let index = find_hexagram_index(z_query)
            .ok_or_else(|| format!("unknown Zhouyi hexagram: {z_query}"))?;
        println!("{}", format_hexagram_detail(index));
        return Ok(());
    }

    if opts.fortune {
        if opts.grid
            || opts.line
            || opts.symbols_only
            || opts.table
            || opts.unicode
            || opts.hexagrams
            || !opts.queries.is_empty()
        {
            return Err("--fortune cannot be combined with other options or queries".to_string());
        }
        let index = random_hexagram_index()?;
        println!("{}", format_fortune(index));
        return Ok(());
    }

    if opts.hexagrams {
        if !opts.queries.is_empty() {
            return Err("queries cannot be combined with --hexagrams".to_string());
        }
        println!("{}", format_hexagrams());
        return Ok(());
    }

    let selected: Vec<Trigram> = if opts.queries.is_empty() {
        BAGUA.to_vec()
    } else {
        let mut matched = Vec::new();
        for t in BAGUA {
            if opts.queries.iter().any(|q| t.matches(q)) {
                matched.push(t);
            }
        }
        if matched.is_empty() {
            return Err(format!(
                "no Bagua trigram matched: {}",
                opts.queries.join(", ")
            ));
        }
        matched
    };

    let output = if opts.table || (opts.unicode && !opts.grid) {
        format_table(&selected, opts.unicode)
    } else if opts.line && !opts.grid {
        if opts.symbols_only {
            format_symbols(&selected)
        } else {
            format_default(&selected)
        }
    } else {
        format_grid(&selected, opts.symbols_only, opts.unicode)
    };

    println!("{output}");
    Ok(())
}

const COMPASS_SVG_SIZE: u32 = 900;
const TAIJI_SVG_SIZE: u32 = 152;
const TAIJI_VIEWBOX_SIZE: f64 = 152.0;
const TAIJI_COMPOSITE_SIZE: u32 = 228;

fn polar_to_cartesian(radius: f64, angle_degrees: f64) -> (f64, f64) {
    let angle = angle_degrees.to_radians();
    (radius * angle.sin(), -radius * angle.cos())
}

fn sector_path(radius_in: f64, radius_out: f64, start: f64, end: f64) -> String {
    let (x1, y1) = polar_to_cartesian(radius_out, start);
    let (x2, y2) = polar_to_cartesian(radius_out, end);
    let (x3, y3) = polar_to_cartesian(radius_in, end);
    let (x4, y4) = polar_to_cartesian(radius_in, start);
    format!(
        "M {x1:.2} {y1:.2} A {radius_out} {radius_out} 0 0 1 {x2:.2} {y2:.2} \
         L {x3:.2} {y3:.2} A {radius_in} {radius_in} 0 0 0 {x4:.2} {y4:.2} Z"
    )
}

fn element_color(element: char) -> &'static str {
    match element {
        '金' => "#9c7938",
        '木' => "#4f7356",
        '水' => "#3a5a75",
        '火' => "#b24030",
        '土' => "#8e6b43",
        _ => "#251e18",
    }
}

fn append_taiji_svg(svg: &mut String, rotation_degrees: f64) {
    write!(
        svg,
        r##"<g id="taiji" transform="rotate({rotation_degrees:.2})">
<circle cx="0" cy="0" r="71.6" fill="#fbf6ec"/>
<path d="M 0 -71.6 A 71.6 71.6 0 0 1 0 71.6 A 35.8 35.8 0 0 1 0 0 A 35.8 35.8 0 0 0 0 -71.6 Z" fill="#9e2f24"/>
<circle cx="0" cy="35.8" r="9.8808" fill="#fbf6ec"/>
<circle cx="0" cy="-35.8" r="9.8808" fill="#9e2f24"/>
</g>
<circle cx="0" cy="0" r="71.6" fill="url(#taijiSheen)" pointer-events="none"/>
<circle cx="0" cy="0" r="71.6" fill="none" stroke="#967030" stroke-width="1.2"/>"##
    )
    .expect("writing SVG to a String cannot fail");
}

fn render_taiji_svg(rotation_degrees: f64) -> String {
    let mut svg = String::with_capacity(1_000);
    write!(
        &mut svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{TAIJI_SVG_SIZE}" height="{TAIJI_SVG_SIZE}" viewBox="-76 -76 152 152">
<defs>
  <radialGradient id="taijiSheen" cx="-23.6" cy="-30" r="103" gradientUnits="userSpaceOnUse">
    <stop offset="0%" stop-color="#fff" stop-opacity=".16"/>
    <stop offset="65%" stop-color="#fff" stop-opacity="0"/>
    <stop offset="100%" stop-color="#000" stop-opacity=".14"/>
  </radialGradient>
</defs>"##
    )
    .expect("writing SVG to a String cannot fail");
    append_taiji_svg(&mut svg, rotation_degrees);
    svg.push_str("</svg>");
    svg
}

fn render_compass_svg(arrangement: BaguaArrangement, rotation_degrees: Option<f64>) -> String {
    let mut svg = String::with_capacity(32_000);
    write!(
        &mut svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{COMPASS_SVG_SIZE}" height="{COMPASS_SVG_SIZE}" viewBox="-300 -300 600 600">
<defs>
  <linearGradient id="bezel" x1="0%" y1="0%" x2="100%" y2="100%">
    <stop offset="0%" stop-color="#c8a86a"/><stop offset="48%" stop-color="#8e6c31"/><stop offset="100%" stop-color="#c8a86a"/>
  </linearGradient>
  <radialGradient id="faceDepth" cx="0" cy="0" r="294" gradientUnits="userSpaceOnUse">
    <stop offset="0%" stop-color="#000" stop-opacity=".06"/>
    <stop offset="75%" stop-color="#000" stop-opacity="0"/>
    <stop offset="100%" stop-color="#000" stop-opacity=".09"/>
  </radialGradient>
  <radialGradient id="taijiSheen" cx="-23.6" cy="-30" r="103" gradientUnits="userSpaceOnUse">
    <stop offset="0%" stop-color="#fff" stop-opacity=".16"/>
    <stop offset="65%" stop-color="#fff" stop-opacity="0"/>
    <stop offset="100%" stop-color="#000" stop-opacity=".14"/>
  </radialGradient>
</defs>
<circle cx="0" cy="0" r="294" fill="url(#bezel)"/>
<circle cx="0" cy="0" r="289" fill="#efe6d6"/>
"##
    )
    .expect("writing SVG to a String cannot fail");

    for degree in (0..360).step_by(5) {
        let angle = degree as f64;
        let (outer_x, outer_y) = polar_to_cartesian(287.5, angle);
        let is_cardinal = degree % 90 == 0;
        let is_mid = degree % 15 == 0;
        let inner_radius = if is_cardinal {
            273.0
        } else if is_mid {
            276.5
        } else {
            281.5
        };
        let (inner_x, inner_y) = polar_to_cartesian(inner_radius, angle);
        let stroke = if is_cardinal || is_mid {
            "#6e583b"
        } else {
            "#8c7a62"
        };
        let width = if is_cardinal {
            1.9
        } else if is_mid {
            1.15
        } else {
            0.7
        };
        let opacity = if is_cardinal {
            0.9
        } else if is_mid {
            0.85
        } else {
            0.52
        };
        write!(
            &mut svg,
            r#"<line x1="{outer_x:.2}" y1="{outer_y:.2}" x2="{inner_x:.2}" y2="{inner_y:.2}" stroke="{stroke}" stroke-width="{width}" stroke-linecap="round" opacity="{opacity}"/>"#
        )
        .expect("writing SVG to a String cannot fail");
    }

    svg.push_str(r##"<circle cx="0" cy="0" r="266" fill="#f7f1e5" stroke="url(#bezel)" stroke-width="1.4"/>"##);
    for (index, direction) in XIANTIAN_DIRECTIONS.iter().enumerate() {
        let angle = index as f64 * 45.0;
        let boundary = angle - 22.5;
        let (x1, y1) = polar_to_cartesian(234.0, boundary);
        let (x2, y2) = polar_to_cartesian(289.0, boundary);
        write!(
            &mut svg,
            r##"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="#cbb89a" stroke-width="1" opacity=".75"/>"##
        )
        .expect("writing SVG to a String cannot fail");

        let (x, y) = polar_to_cartesian(250.0, angle);
        let rotation = if angle > 90.0 && angle < 270.0 {
            angle + 180.0
        } else {
            angle
        };
        let fill = if index % 2 == 0 { "#9a2f24" } else { "#4c4034" };
        let font_size = if index % 2 == 0 { 14.0 } else { 12.2 };
        let weight = if index % 2 == 0 { 700 } else { 500 };
        write!(
            &mut svg,
            r#"<text transform="translate({x:.2} {y:.2}) rotate({rotation:.1})" text-anchor="middle" dominant-baseline="central" font-family="Noto Serif SC, Songti SC, STSong, SimSun, Georgia, serif" font-size="{font_size}" font-weight="{weight}" letter-spacing="2.4" fill="{fill}">{direction}</text>"#
        )
        .expect("writing SVG to a String cannot fail");

        if index % 2 == 0 {
            let (diamond_x, diamond_y) = polar_to_cartesian(289.0, angle);
            write!(
                &mut svg,
                r##"<g transform="translate({diamond_x:.2} {diamond_y:.2}) rotate({angle:.1})"><polygon points="0,-4.5 3.6,0 0,4.5 -3.6,0" fill="#9a2f24" stroke="#f7f1e5" stroke-width=".9"/></g>"##
            )
            .expect("writing SVG to a String cannot fail");
        }
    }

    svg.push_str(
        r##"<circle cx="0" cy="0" r="234" fill="none" stroke="url(#bezel)" stroke-width="2"/>
<circle cx="0" cy="0" r="229.5" fill="none" stroke="#cbb89a" stroke-width=".8"/>"##,
    );

    for (position, &trigram_index) in arrangement.ring().iter().enumerate() {
        let trigram = BAGUA[trigram_index];
        let center = position as f64 * 45.0;
        let start = center - 22.5;
        let end = center + 22.5;
        let sector_fill = if position % 2 == 0 {
            "#fcf8ef"
        } else {
            "#f8f2e6"
        };
        write!(
            &mut svg,
            r##"<path d="{}" fill="{sector_fill}" stroke="#cbb89a" stroke-width="1"/>
<path d="{}" fill="#f4ede0" stroke="#cbb89a" stroke-width=".85"/>
<path d="{}" fill="#ede3d1" stroke="#cbb89a" stroke-width=".75"/>"##,
            sector_path(144.0, 229.5, start, end),
            sector_path(102.0, 144.0, start, end),
            sector_path(76.0, 102.0, start, end),
        )
        .expect("writing SVG to a String cannot fail");

        write!(&mut svg, r#"<g transform="rotate({center:.1})">"#)
            .expect("writing SVG to a String cannot fail");
        for (line_index, radius) in [165.0, 186.0, 207.0].iter().enumerate() {
            let y = -radius - 4.75;
            if trigram.bits[line_index] {
                write!(
                    &mut svg,
                    r##"<rect x="-31" y="{y:.2}" width="62" height="9.5" rx="2" fill="#28211b"/>"##
                )
                .expect("writing SVG to a String cannot fail");
            } else {
                write!(
                    &mut svg,
                    r##"<rect x="-31" y="{y:.2}" width="25" height="9.5" rx="2" fill="#28211b"/><rect x="6" y="{y:.2}" width="25" height="9.5" rx="2" fill="#28211b"/>"##
                )
                .expect("writing SVG to a String cannot fail");
            }
        }
        svg.push_str("</g>");

        let (name_x, name_y) = polar_to_cartesian(123.0, center);
        let text_rotation = if center > 90.0 && center < 270.0 {
            center + 180.0
        } else {
            center
        };
        write!(
            &mut svg,
            r##"<text transform="translate({name_x:.2} {name_y:.2}) rotate({text_rotation:.1})" text-anchor="middle" dominant-baseline="central" font-family="Noto Serif SC, Songti SC, STSong, SimSun, Georgia, serif" fill="#251e18">
<tspan font-size="19" font-weight="700">{}</tspan><tspan font-size="12" fill="#9a7432" dx="3">·</tspan><tspan font-size="13.5" font-weight="500" fill="#6b5e4f" dx="3">{}</tspan>
<tspan x="0" dy="11" font-size="7.5" font-family="sans-serif" font-weight="500" letter-spacing=".2" fill="#6b5e4f">{}</tspan></text>"##,
            trigram.name, trigram.nature, trigram.pinyin_tone
        )
        .expect("writing SVG to a String cannot fail");

        let (element_x, element_y) = polar_to_cartesian(89.0, center);
        let color = element_color(trigram.element);
        write!(
            &mut svg,
            r##"<g transform="translate({element_x:.2} {element_y:.2}) rotate({text_rotation:.1})"><circle cx="-10" cy="0" r="3.2" fill="{color}"/><text x="5" y=".5" text-anchor="middle" dominant-baseline="central" font-family="Noto Serif SC, Songti SC, STSong, SimSun, Georgia, serif" font-size="12" font-weight="600" fill="{color}">{}</text></g>"##,
            trigram.element
        )
        .expect("writing SVG to a String cannot fail");
    }

    svg.push_str(
        r##"<circle cx="0" cy="0" r="144" fill="none" stroke="url(#bezel)" stroke-width="1.3"/>
<circle cx="0" cy="0" r="102" fill="none" stroke="#cbb89a" stroke-width="1"/>
<circle cx="0" cy="0" r="294" fill="url(#faceDepth)" pointer-events="none"/>
<circle cx="0" cy="0" r="76" fill="url(#bezel)"/>"##,
    );
    for index in 0..8 {
        let (x, y) = polar_to_cartesian(74.0, index as f64 * 45.0);
        write!(
            &mut svg,
            r##"<circle cx="{x:.2}" cy="{y:.2}" r="1.05" fill="#f7f1e5" opacity=".88"/>"##
        )
        .expect("writing SVG to a String cannot fail");
    }

    if let Some(rotation_degrees) = rotation_degrees {
        append_taiji_svg(&mut svg, rotation_degrees);
    }
    svg.push_str("</svg>");
    svg
}

fn render_svg_image(
    svg: &str,
    font_resolver: &resvg::usvg::FontdbResolver,
) -> io::Result<DynamicImage> {
    let options = resvg::usvg::Options::default();
    let resolvers = resvg::usvg::Resolvers {
        font: font_resolver,
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(&svg, &options, &resolvers)
        .map_err(|error| io::Error::other(format!("could not parse compass SVG: {error}")))?;
    let size = tree.size().to_int_size();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size.width(), size.height())
        .ok_or_else(|| io::Error::other("could not allocate compass image"))?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::default(),
        &mut pixmap.as_mut(),
    );
    let image = image::RgbaImage::from_raw(size.width(), size.height(), pixmap.data().to_vec())
        .ok_or_else(|| io::Error::other("could not create compass image pixels"))?;
    Ok(DynamicImage::ImageRgba8(image))
}

fn render_compass_image(
    arrangement: BaguaArrangement,
    rotation_degrees: Option<f64>,
    font_resolver: &resvg::usvg::FontdbResolver,
) -> io::Result<DynamicImage> {
    render_svg_image(
        &render_compass_svg(arrangement, rotation_degrees),
        font_resolver,
    )
}

fn render_taiji_image(
    rotation_degrees: f64,
    font_resolver: &resvg::usvg::FontdbResolver,
) -> io::Result<DynamicImage> {
    render_svg_image(&render_taiji_svg(rotation_degrees), font_resolver)
}

struct TaijiRenderer {
    source: resvg::tiny_skia::Pixmap,
    backgrounds: [image::RgbaImage; 2],
}

impl TaijiRenderer {
    fn new(
        font_resolver: &resvg::usvg::FontdbResolver,
        compass_images: &[DynamicImage; 2],
    ) -> io::Result<Self> {
        let source = render_taiji_image(0.0, font_resolver)?.to_rgba8();
        let size = resvg::tiny_skia::IntSize::from_wh(TAIJI_SVG_SIZE, TAIJI_SVG_SIZE)
            .expect("Taiji SVG dimensions are nonzero");
        let source = resvg::tiny_skia::Pixmap::from_vec(source.into_raw(), size)
            .ok_or_else(|| io::Error::other("could not create Taiji animation source"))?;
        let offset = (COMPASS_SVG_SIZE - TAIJI_COMPOSITE_SIZE) / 2;
        let crop_background = |image: &DynamicImage| {
            let image = image.to_rgba8();
            let crop = image::imageops::crop_imm(
                &image,
                offset,
                offset,
                TAIJI_COMPOSITE_SIZE,
                TAIJI_COMPOSITE_SIZE,
            )
            .to_image();
            image::imageops::resize(
                &crop,
                TAIJI_SVG_SIZE,
                TAIJI_SVG_SIZE,
                image::imageops::FilterType::Lanczos3,
            )
        };
        let backgrounds = [
            crop_background(&compass_images[0]),
            crop_background(&compass_images[1]),
        ];
        Ok(Self {
            source,
            backgrounds,
        })
    }

    fn render(
        &self,
        rotation_degrees: f64,
        arrangement: BaguaArrangement,
    ) -> io::Result<DynamicImage> {
        let mut pixmap = resvg::tiny_skia::Pixmap::new(TAIJI_SVG_SIZE, TAIJI_SVG_SIZE)
            .ok_or_else(|| io::Error::other("could not allocate Taiji animation frame"))?;
        let center = TAIJI_SVG_SIZE as f32 / 2.0;
        pixmap.draw_pixmap(
            0,
            0,
            self.source.as_ref(),
            &resvg::tiny_skia::PixmapPaint {
                quality: resvg::tiny_skia::FilterQuality::Bilinear,
                ..Default::default()
            },
            resvg::tiny_skia::Transform::from_rotate_at(
                rotation_degrees as f32,
                center,
                center,
            ),
            None,
        );
        let taiji = image::RgbaImage::from_raw(
            TAIJI_SVG_SIZE,
            TAIJI_SVG_SIZE,
            pixmap.data().to_vec(),
        )
        .ok_or_else(|| io::Error::other("could not create Taiji animation pixels"))?;
        let mut composite = self.backgrounds[arrangement.index()].clone();
        image::imageops::overlay(&mut composite, &taiji, 0, 0);
        for pixel in composite.pixels_mut() {
            pixel.0[3] = u8::MAX;
        }
        Ok(DynamicImage::ImageRgba8(composite))
    }
}

fn new_frame_protocol(
    picker: &Picker,
    image: DynamicImage,
    kitty_image_id: Option<u32>,
) -> StatefulProtocol {
    if let (ProtocolType::Kitty, Some(id)) = (picker.protocol_type(), kitty_image_id) {
        let compression = picker
            .capabilities()
            .contains(&Capability::KittyCompression);
        let shared_memory = picker
            .capabilities()
            .contains(&Capability::KittySharedMemory);
        return StatefulProtocol::new(
            image,
            picker.font_size(),
            None,
            StatefulProtocolType::Kitty(StatefulKitty::new(
                id,
                picker.tmux_detected(),
                compression,
                shared_memory,
            )),
        );
    }
    picker.new_resize_protocol(image)
}

fn centered_image_area(available: Rect, image_state: &StatefulProtocol) -> Rect {
    let image_size = image_state.size_for(
        Resize::Fit(None),
        Size::new(available.width, available.height),
    );
    Rect::new(
        available.x + available.width.saturating_sub(image_size.width) / 2,
        available.y + available.height.saturating_sub(image_size.height) / 2,
        image_size.width,
        image_size.height,
    )
}

fn taiji_overlay_area(compass: Rect) -> Rect {
    if compass.width == 0 || compass.height == 0 {
        return Rect::new(compass.x, compass.y, 0, 0);
    }
    let ratio = TAIJI_VIEWBOX_SIZE / 600.0;
    let width = ((f64::from(compass.width) * ratio).round() as u16)
        .max(1)
        .min(compass.width);
    let height = ((f64::from(compass.height) * ratio).round() as u16)
        .max(1)
        .min(compass.height);
    Rect::new(
        compass.x + (compass.width - width) / 2,
        compass.y + (compass.height - height) / 2,
        width,
        height,
    )
}

fn render_chrome(frame: &mut ratatui::Frame<'_>, arrangement: BaguaArrangement) -> Rect {
    let areas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(frame.area());
    frame.render_widget(
        Paragraph::new(arrangement.title())
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Rgb(216, 180, 106))),
        areas[0],
    );
    frame.render_widget(
        Paragraph::new("Tab 切換卦序 · q / Esc / Ctrl-C 退出")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Rgb(110, 98, 85))),
        areas[2],
    );
    areas[1]
}

fn check_encoding_result(image_state: &mut StatefulProtocol) -> io::Result<()> {
    if let Some(Err(error)) = image_state.last_encoding_result() {
        return Err(io::Error::other(format!(
            "could not encode compass for terminal: {error}"
        )));
    }
    Ok(())
}

struct TerminalSession;

impl TerminalSession {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        if let Err(error) = execute!(io::stdout(), EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(error);
        }
        if let Err(error) = execute!(io::stdout(), Hide) {
            let _ = execute!(io::stdout(), LeaveAlternateScreen);
            let _ = disable_raw_mode();
            return Err(error);
        }
        Ok(Self)
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), Show, ResetColor, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

struct KittyImageCleanup(Vec<u32>);

impl Drop for KittyImageCleanup {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        for id in &self.0 {
            let _ = write!(stdout, "\x1b_Ga=d,d=I,i={id};\x1b\\");
        }
        let _ = stdout.flush();
    }
}

fn create_kitty_image_id() -> io::Result<u32> {
    let mut bytes = [0; 4];
    getrandom::fill(&mut bytes)
        .map_err(|error| io::Error::other(format!("could not allocate image id: {error}")))?;
    Ok(u32::from_ne_bytes(bytes).max(1))
}

fn run_interactive() -> io::Result<()> {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        return Err(io::Error::new(
            io::ErrorKind::NotConnected,
            "interactive mode requires a terminal",
        ));
    }

    let _terminal_session = TerminalSession::enter()?;
    let picker = Picker::from_query_stdio_with_options(QueryStdioOptions {
        kitty_compression: true,
        ..Default::default()
    })
    .map_err(|error| io::Error::other(format!("could not detect terminal graphics: {error}")))?;
    if picker.protocol_type() == ProtocolType::Halfblocks {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "terminal does not support inline graphics; use Ghostty, Kitty, WezTerm, iTerm2, or a Sixel-compatible terminal",
        ));
    }

    let (compass_kitty_id, taiji_kitty_id) = if picker.protocol_type() == ProtocolType::Kitty {
        (Some(create_kitty_image_id()?), Some(create_kitty_image_id()?))
    } else {
        (None, None)
    };
    let _kitty_image_cleanup = KittyImageCleanup(
        [compass_kitty_id, taiji_kitty_id]
            .into_iter()
            .flatten()
            .collect(),
    );
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let font_resolver = resvg::usvg::FontdbResolver::system();
    let compass_images = if picker.protocol_type() == ProtocolType::Kitty {
        Some([
            render_compass_image(BaguaArrangement::Xiantian, None, &font_resolver)?,
            render_compass_image(BaguaArrangement::Wenwang, None, &font_resolver)?,
        ])
    } else {
        None
    };
    let taiji_renderer = compass_images
        .as_ref()
        .map(|images| TaijiRenderer::new(&font_resolver, images))
        .transpose()?;
    let mut arrangement = BaguaArrangement::Xiantian;
    let mut compass_state = compass_images.as_ref().map(|images| {
        new_frame_protocol(
            &picker,
            images[arrangement.index()].clone(),
            compass_kitty_id,
        )
    });
    let started = Instant::now();
    let mut next_frame = Instant::now();
    let frame_interval = match picker.protocol_type() {
        ProtocolType::Kitty
            if picker
                .capabilities()
                .contains(&Capability::KittyCompression) =>
        {
            Duration::from_millis(16)
        }
        ProtocolType::Kitty => Duration::from_millis(33),
        ProtocolType::Iterm2 => Duration::from_millis(33),
        ProtocolType::Sixel => Duration::from_millis(50),
        ProtocolType::Halfblocks => unreachable!("unsupported protocol was rejected above"),
    };
    loop {
        let now = Instant::now();
        if now >= next_frame {
            let rotation_degrees = started.elapsed().as_secs_f64() * 10.0 % 360.0;
            if picker.protocol_type() == ProtocolType::Kitty {
                let base_state = compass_state
                    .as_mut()
                    .expect("Kitty mode initializes the static compass state");
                let mut taiji_state = new_frame_protocol(
                    &picker,
                    taiji_renderer
                        .as_ref()
                        .expect("Kitty mode initializes the Taiji renderer")
                        .render(rotation_degrees, arrangement)?,
                    taiji_kitty_id,
                );
                terminal.draw(|frame| {
                    let available = render_chrome(frame, arrangement);
                    let compass_area = centered_image_area(available, base_state);
                    if compass_area.width > 0 && compass_area.height > 0 {
                        frame.render_stateful_widget(
                            StatefulImage::new().resize(Resize::Fit(None)),
                            compass_area,
                            base_state,
                        );
                        let overlay_bounds = taiji_overlay_area(compass_area);
                        let taiji_area = centered_image_area(overlay_bounds, &taiji_state);
                        frame.render_stateful_widget(
                            StatefulImage::new().resize(Resize::Fit(None)),
                            taiji_area,
                            &mut taiji_state,
                        );
                    }
                })?;
                check_encoding_result(base_state)?;
                check_encoding_result(&mut taiji_state)?;
            } else {
                let image = render_compass_image(
                    arrangement,
                    Some(rotation_degrees),
                    &font_resolver,
                )?;
                let mut image_state = new_frame_protocol(&picker, image, None);
                terminal.draw(|frame| {
                    let available = render_chrome(frame, arrangement);
                    let image_area = centered_image_area(available, &image_state);
                    frame.render_stateful_widget(
                        StatefulImage::new().resize(Resize::Fit(None)),
                        image_area,
                        &mut image_state,
                    );
                })?;
                check_encoding_result(&mut image_state)?;
            }
            next_frame = Instant::now() + frame_interval;
        }

        if event::poll(next_frame.saturating_duration_since(Instant::now()))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    if key.code == KeyCode::Tab {
                        arrangement = arrangement.toggle();
                        if let Some(images) = &compass_images {
                            compass_state = Some(new_frame_protocol(
                                &picker,
                                images[arrangement.index()].clone(),
                                compass_kitty_id,
                            ));
                        }
                        next_frame = Instant::now();
                    } else if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc)
                        || (key.code == KeyCode::Char('c')
                            && key.modifiers.contains(KeyModifiers::CONTROL))
                    {
                        break;
                    }
                }
            }
        }
    }
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    #[test]
    fn default_output_matches_standard_bagua_order() {
        let expected = "\
☰ ☷ ☳ ☴ ☵ ☲ ☶ ☱
乾 坤 震 巽 坎 离 艮 兑
天 地 雷 风 水 火 山 泽";
        assert_eq!(format_default(&BAGUA), expected);
    }

    #[test]
    fn symbols_only_output() {
        assert_eq!(format_symbols(&BAGUA), "☰ ☷ ☳ ☴ ☵ ☲ ☶ ☱");
    }

    #[test]
    fn hexagram_output_pairs_unicode_symbols_with_names_in_an_eight_by_eight_grid() {
        let out = format_hexagrams();
        let rows: Vec<_> = out.lines().collect();

        assert_eq!(rows.len(), 8);
        for (row_index, row) in rows.iter().enumerate() {
            let cells: Vec<_> = row.split_whitespace().collect();
            assert_eq!(cells.len(), 16);
            let mut symbol_columns = Vec::new();
            let mut terminal_column = 0;
            for ch in row.chars() {
                if (0x4DC0..=0x4DFF).contains(&(ch as u32)) {
                    symbol_columns.push(terminal_column);
                }
                terminal_column += if ch.is_ascii() { 1 } else { 2 };
            }
            assert!(symbol_columns
                .windows(2)
                .all(|pair| pair[1] - pair[0] == 9));

            for column_index in 0..8 {
                let index = row_index * 8 + column_index;
                let expected = char::from_u32(
                    0x4DC0 + index as u32,
                )
                .unwrap()
                .to_string();
                assert_eq!(cells[column_index * 2], expected);
                assert_eq!(cells[column_index * 2 + 1], HEXAGRAM_NAMES[index]);
            }
        }

        assert_eq!(HEXAGRAM_NAMES[0], "乾");
        assert_eq!(HEXAGRAM_NAMES[63], "未濟");
    }

    #[test]
    fn random_byte_maps_uniformly_to_the_half_open_hexagram_range() {
        let mut counts = [0; 64];
        for byte in u8::MIN..=u8::MAX {
            counts[hexagram_index_from_byte(byte)] += 1;
        }
        assert!(counts.iter().all(|count| *count == 4));
    }

    #[test]
    fn every_hexagram_has_a_judgment_and_six_or_seven_line_texts() {
        assert_eq!(HEXAGRAM_NAMES.len(), 64);
        assert_eq!(hexagram_texts::HEXAGRAM_TEXTS.len(), 64);
        assert!(hexagram_texts::HEXAGRAM_TEXTS
            .iter()
            .all(|text| !text.judgment.is_empty() && (6..=7).contains(&text.lines.len())));
    }

    #[test]
    fn every_index_maps_to_the_expected_king_wen_hexagram_and_judgment() {
        let expected = [
            ("乾", "元亨。利貞。"),
            ("坤", "元亨。利牝馬之貞。"),
            ("屯", "元亨，利貞。勿用有攸往，利建侯。"),
            ("蒙", "亨。匪我求童蒙，童蒙求我。初筮告，再三瀆，瀆則不告。利貞。"),
            ("需", "有孚，光亨。貞吉，利涉大川。"),
            ("訟", "有孚，窒，惕，中吉，終凶。利見大人，不利涉大川。"),
            ("師", "貞丈人吉，无咎。"),
            ("比", "吉。原筮元永貞，无咎。不寧方來，後夫凶。"),
            ("小畜", "亨。密雲不雨，自我西郊。"),
            ("履", "履虎尾，不咥人，亨。"),
            ("泰", "小往大來，吉亨。"),
            ("否", "否之匪人，不利君子貞，大往小來。"),
            ("同人", "同人于野，亨。 利涉大川，利君子貞。"),
            ("大有", "元亨。"),
            ("謙", "亨，君子有終。"),
            ("豫", "利建侯行師。"),
            ("隨", "元亨。利貞。无咎。"),
            ("蠱", "元亨。利涉大川。先甲三日，後甲三日。"),
            ("臨", "元亨。利貞。至于八月有凶。"),
            ("觀", "盥而不薦，有孚顒若。"),
            ("噬嗑", "亨。利用獄。"),
            ("賁", "亨。小利有攸往。"),
            ("剝", "不利。有攸往。"),
            ("復", "亨。出入无疾，朋來无咎。反復其道，七日來復，利有攸往。"),
            ("无妄", "元亨。利貞。其匪正有眚，不利有攸往。"),
            ("大畜", "利貞，不家食吉，利涉大川。"),
            ("頤", "貞吉。觀頤，自求口實。"),
            ("大過", "棟橈，利有攸往，亨。"),
            ("坎", "有孚，維心亨。行有尚。"),
            ("離", "利貞。亨。畜牝牛，吉。"),
            ("咸", "亨。利貞。取女吉。"),
            ("恆", "亨，无咎。利貞，利有攸往。"),
            ("遯", "亨。小利貞。"),
            ("大壯", "利貞。"),
            ("晉", "康侯用錫馬蕃庶，晝日三接。"),
            ("明夷", "利艱貞。"),
            ("家人", "利女貞。"),
            ("睽", "小事吉。"),
            ("蹇", "利西南，不利東北；利見大人，貞吉。"),
            ("解", "利西南，无所往，其來復吉。有攸往，夙吉。"),
            ("損", "有孚，元吉。无咎，可貞，利有攸往。曷之用？二簋可用享。"),
            ("益", "利有攸往。利涉大川。"),
            ("夬", "揚于王庭，孚號，有厲，告自邑，不利即戎，利有攸往。"),
            ("姤", "女壯，勿用取女。"),
            ("萃", "王假有廟，利見大人，亨。利貞。用大牲吉，利有攸往。"),
            ("升", "元亨，用見大人，勿恤，南征吉。"),
            ("困", "亨，貞大人吉，无咎，有言不信。"),
            ("井", "改邑不改井，无喪无得，往來井井。汔至亦未繘井。羸其瓶，凶。"),
            ("革", "已日乃孚，元亨。利貞。悔亡。"),
            ("鼎", "元吉，亨。"),
            ("震", "亨。震來虩虩，笑言啞啞。震驚百里，不喪匕鬯。"),
            ("艮", "艮其背，不獲其身，行其庭，不見其人，无咎。"),
            ("漸", "女歸吉，利貞。"),
            ("歸妹", "征凶，无攸利。"),
            ("豐", "亨。王假之，勿憂，宜日中。"),
            ("旅", "小亨，旅貞吉。"),
            ("巽", "小亨。利有攸往。利見大人。"),
            ("兌", "亨。利貞。"),
            ("渙", "亨，王假有廟，利涉大川，利貞。"),
            ("節", "亨。苦節不可貞。"),
            ("中孚", "豚魚吉，利涉大川，利貞。"),
            ("小過", "亨。利貞。可小事，不可大事。飛鳥遺之音，不宜上宜下，大吉。"),
            ("既濟", "亨小。利貞。初吉終亂。"),
            ("未濟", "亨。小狐汔濟，濡其尾，无攸利。"),
        ];

        assert_eq!(expected.len(), 64);
        for (index, (name, judgment)) in expected.iter().enumerate() {
            let symbol = char::from_u32(0x4DC0 + index as u32).unwrap();
            let output = format_fortune(index);
            assert_eq!(HEXAGRAM_NAMES[index], *name, "name at index {index}");
            assert_eq!(
                hexagram_texts::HEXAGRAM_TEXTS[index].judgment[0],
                *judgment,
                "judgment at index {index}"
            );
            assert!(
                output.starts_with(&format!(
                    "Random number: {index}\n第{}卦  {symbol} {name}\n卦辞：{judgment}",
                    index + 1
                )),
                "fortune mapping at index {index}"
            );
        }
    }

    #[test]
    fn unicode_code_points_are_accurate() {
        let expected = [
            ('乾', "U+4E7E", '☰', "U+2630", '天', "U+5929"),
            ('坤', "U+5764", '☷', "U+2637", '地', "U+5730"),
            ('震', "U+9707", '☳', "U+2633", '雷', "U+96F7"),
            ('巽', "U+5DFD", '☴', "U+2634", '风', "U+98CE"),
            ('坎', "U+574E", '☵', "U+2635", '水', "U+6C34"),
            ('离', "U+79BB", '☲', "U+2632", '火', "U+706B"),
            ('艮', "U+826E", '☶', "U+2636", '山', "U+5C71"),
            ('兑', "U+5151", '☱', "U+2631", '泽', "U+6CFD"),
        ];

        for (t, (name, name_cp, sym, sym_cp, nat, nat_cp)) in BAGUA.iter().zip(expected) {
            assert_eq!(t.name, name);
            assert_eq!(Trigram::code_point(t.name), name_cp);
            assert_eq!(t.symbol, sym);
            assert_eq!(Trigram::code_point(t.symbol), sym_cp);
            assert_eq!(t.nature, nat);
            assert_eq!(Trigram::code_point(t.nature), nat_cp);
        }
    }

    #[test]
    fn query_matching_works_across_fields() {
        assert!(BAGUA[0].matches("乾"));
        assert!(BAGUA[0].matches("天"));
        assert!(BAGUA[0].matches("☰"));
        assert!(BAGUA[0].matches("Qian"));
        assert!(BAGUA[0].matches("U+2630"));
        assert!(BAGUA[0].matches("2630"));
        assert!(!BAGUA[0].matches("坤"));
    }

    #[test]
    fn table_output_includes_header_and_rows() {
        let out = format_table(&BAGUA[..2], false);
        assert_eq!(
            out,
            "卦名\t符号\t自然意象\tUnicode\n乾\t☰\t天\tU+2630\n坤\t☷\t地\tU+2637"
        );
    }

    #[test]
    fn grid_output_matches_xiantian_bagua_diagram() {
        let out = format_grid(&BAGUA, false, false);
        let expected = "\
兑　泽    乾　天    巽　风
  ☱        ☰        ☴

离　火              坎　水
  ☲        ☯         ☵

震　雷    坤　地    艮　山
  ☳        ☷        ☶";
        assert_eq!(out, expected);
    }

    #[test]
    fn grid_symbols_only_output() {
        let out = format_grid(&BAGUA, true, false);
        let expected = "\
☱  ☰  ☴
☲  ☯   ☵
☳  ☷  ☶";
        assert_eq!(out, expected);
    }

    #[test]
    fn unicode_grid_includes_taiji_code_point_at_the_center() {
        let out = format_grid(&BAGUA, false, true);
        assert!(out.lines().nth(4).unwrap().contains("☯ U+262F"));
    }

    #[test]
    fn line_flag_parses_cleanly() {
        let opts = parse_args(["-l".to_string(), "-s".to_string()])
            .unwrap()
            .unwrap();
        assert!(opts.line);
        assert!(opts.symbols_only);
        assert!(!opts.grid);
    }

    #[test]
    fn interactive_flag_parses_and_rejects_other_modes() {
        let opts = parse_args(["-i".to_string()]).unwrap().unwrap();
        assert!(opts.interactive);
        assert!(validate_interactive_options(&opts).is_ok());

        let conflicting = parse_args(["--interactive".to_string(), "--grid".to_string()])
            .unwrap()
            .unwrap();
        assert!(validate_interactive_options(&conflicting).is_err());
    }

    #[test]
    fn compass_animation_rotates_only_the_taiji() {
        let still = render_compass_svg(BaguaArrangement::Xiantian, Some(0.0));
        let rotating = render_compass_svg(BaguaArrangement::Xiantian, Some(180.0));
        let still_rotation = r#"id="taiji" transform="rotate(0.00)""#;
        let rotating_rotation = r#"id="taiji" transform="rotate(180.00)""#;

        assert!(still.contains(still_rotation));
        assert!(rotating.contains(rotating_rotation));
        assert_eq!(
            still.replace(still_rotation, r#"id="taiji" transform="rotate(ANIMATED)""#),
            rotating.replace(
                rotating_rotation,
                r#"id="taiji" transform="rotate(ANIMATED)""#
            )
        );
    }

    #[test]
    fn compass_svg_rasterizes_to_a_transparent_square_image() {
        let font_resolver = resvg::usvg::FontdbResolver::system();
        let image = render_compass_image(
            BaguaArrangement::Xiantian,
            Some(0.0),
            &font_resolver,
        )
        .unwrap()
        .to_rgba8();
        assert_eq!(image.width(), COMPASS_SVG_SIZE);
        assert_eq!(image.height(), COMPASS_SVG_SIZE);
        assert_eq!(image.get_pixel(0, 0).0[3], 0);
        assert!(
            image
                .get_pixel(COMPASS_SVG_SIZE / 2, COMPASS_SVG_SIZE / 2)
                .0[3]
                > 0
        );
    }

    #[test]
    fn taiji_overlay_composes_to_the_same_compass_frame() {
        let font_resolver = resvg::usvg::FontdbResolver::system();
        let mut layered = render_compass_image(BaguaArrangement::Xiantian, None, &font_resolver)
            .unwrap()
            .to_rgba8();
        let base = layered.clone();
        let compass_images = [
            DynamicImage::ImageRgba8(base.clone()),
            render_compass_image(BaguaArrangement::Wenwang, None, &font_resolver).unwrap(),
        ];
        let taiji = TaijiRenderer::new(&font_resolver, &compass_images)
            .unwrap()
            .render(137.0, BaguaArrangement::Xiantian)
            .unwrap()
            .to_rgba8();
            assert_eq!(taiji.dimensions(), (TAIJI_SVG_SIZE, TAIJI_SVG_SIZE));
        assert!(taiji.pixels().all(|pixel| pixel.0[3] == u8::MAX));
            let offset = (COMPASS_SVG_SIZE - TAIJI_COMPOSITE_SIZE) / 2;
            let background_crop = image::imageops::crop_imm(
                &base,
                offset,
                offset,
                TAIJI_COMPOSITE_SIZE,
                TAIJI_COMPOSITE_SIZE,
            )
            .to_image();
            let background_crop = image::imageops::resize(
                &background_crop,
                TAIJI_SVG_SIZE,
                TAIJI_SVG_SIZE,
                image::imageops::FilterType::Lanczos3,
            );
            for (x, y) in [
                (0, 0),
                (TAIJI_SVG_SIZE - 1, 0),
                (0, TAIJI_SVG_SIZE - 1),
                (TAIJI_SVG_SIZE - 1, TAIJI_SVG_SIZE - 1),
            ] {
                assert_eq!(
                    &taiji.get_pixel(x, y).0[..3],
                    &background_crop.get_pixel(x, y).0[..3]
                );
            }
            let taiji = image::imageops::resize(
                &taiji,
                TAIJI_COMPOSITE_SIZE,
                TAIJI_COMPOSITE_SIZE,
                image::imageops::FilterType::Lanczos3,
            );
            image::imageops::overlay(
                &mut layered,
                &taiji,
                i64::from(offset),
                i64::from(offset),
            );

        let complete = render_compass_image(
            BaguaArrangement::Xiantian,
            Some(137.0),
            &font_resolver,
        )
        .unwrap()
        .to_rgba8();
        let offset = (COMPASS_SVG_SIZE - TAIJI_COMPOSITE_SIZE) / 2;
        let outside_overlay_differs = (0..COMPASS_SVG_SIZE).any(|y| {
            (0..COMPASS_SVG_SIZE).any(|x| {
                let outside_overlay = x < offset
                    || x >= offset + TAIJI_COMPOSITE_SIZE
                    || y < offset
                    || y >= offset + TAIJI_COMPOSITE_SIZE;
                outside_overlay && layered.get_pixel(x, y) != complete.get_pixel(x, y)
            })
        });
        assert!(!outside_overlay_differs);
        assert_ne!(layered.get_pixel(450, 400), base.get_pixel(450, 400));
        assert_ne!(layered.get_pixel(450, 500), base.get_pixel(450, 500));
    }

    #[test]
    fn cached_taiji_renderer_rotates_the_sprite() {
        let font_resolver = resvg::usvg::FontdbResolver::system();
        let compass_images = [
            render_compass_image(BaguaArrangement::Xiantian, None, &font_resolver).unwrap(),
            render_compass_image(BaguaArrangement::Wenwang, None, &font_resolver).unwrap(),
        ];
        let renderer = TaijiRenderer::new(&font_resolver, &compass_images).unwrap();
        let still = renderer
            .render(0.0, BaguaArrangement::Xiantian)
            .unwrap()
            .to_rgba8();
        let rotated = renderer
            .render(180.0, BaguaArrangement::Xiantian)
            .unwrap()
            .to_rgba8();

        assert_eq!(still.dimensions(), (TAIJI_SVG_SIZE, TAIJI_SVG_SIZE));
        assert_ne!(still, rotated);
    }

    #[test]
    fn tab_switches_between_xiantian_and_wenwang_arrangements() {
        assert_eq!(
            BaguaArrangement::Xiantian.toggle(),
            BaguaArrangement::Wenwang
        );
        assert_eq!(
            BaguaArrangement::Wenwang.toggle(),
            BaguaArrangement::Xiantian
        );

        let xiantian = render_compass_svg(BaguaArrangement::Xiantian, None);
        let wenwang = render_compass_svg(BaguaArrangement::Wenwang, None);
        let positions = |svg: &str, order: &[usize; 8]| {
            order.map(|index| {
                let name = BAGUA[index].name;
                svg.find(&format!("font-weight=\"700\">{name}</tspan>"))
                    .unwrap()
            })
        };
        assert!(positions(&xiantian, &XIANTIAN_RING)
            .windows(2)
            .all(|pair| pair[0] < pair[1]));
        assert!(positions(&wenwang, &WENWANG_RING)
            .windows(2)
            .all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn kitty_animation_frames_reuse_one_graphics_image_id() {
        let mut picker = Picker::halfblocks();
        picker.set_protocol_type(ProtocolType::Kitty);
        let image_id = 0x123456;
        let mut terminal = Terminal::new(TestBackend::new(30, 10)).unwrap();
        let mut outputs = Vec::new();

        for color in [image::Rgba([180, 40, 30, 255]), image::Rgba([30, 80, 180, 255])] {
            let image = DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(60, 60, color));
            let mut state = new_frame_protocol(&picker, image, Some(image_id));
            terminal
                .draw(|frame| {
                    frame.render_stateful_widget(
                        StatefulImage::new().resize(Resize::Fit(None)),
                        frame.area(),
                        &mut state,
                    );
                })
                .unwrap();
            assert!(matches!(state.last_encoding_result(), Some(Ok(()))));
            let output = terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(output.contains(&format!("i={image_id},a=T")));
            outputs.push(output);
        }

        assert_ne!(outputs[0], outputs[1]);
    }

    #[test]
    fn new_modes_use_consistent_uppercase_short_options() {
        let hexagrams = parse_args(["-H".to_string()]).unwrap().unwrap();
        let fortune = parse_args(["-F".to_string()]).unwrap().unwrap();

        assert!(hexagrams.hexagrams);
        assert!(fortune.fortune);
    }

    #[test]
    fn every_hexagram_has_authoritative_commentaries_and_trigrams() {
        for (idx, text) in hexagram_texts::HEXAGRAM_TEXTS.iter().enumerate() {
            assert!(text.upper_trigram < 8, "invalid upper trigram at {idx}");
            assert!(text.lower_trigram < 8, "invalid lower trigram at {idx}");
            assert!(!text.tuan.is_empty(), "missing tuan at {idx}");
            assert!(!text.daxiang.is_empty(), "missing daxiang at {idx}");
            assert_eq!(
                text.xiaoxiang.len(),
                text.lines.len(),
                "xiaoxiang count mismatch at {idx}"
            );
        }
    }

    #[test]
    fn zhouyi_lookup_supports_number_names_and_symbols() {
        assert_eq!(find_hexagram_index("1"), Some(0));
        assert_eq!(find_hexagram_index("64"), Some(63));
        assert_eq!(find_hexagram_index("既濟"), Some(62));
        assert_eq!(find_hexagram_index("既济"), Some(62));
        assert_eq!(find_hexagram_index("䷀"), Some(0));
        assert_eq!(find_hexagram_index("0"), None);
        assert_eq!(find_hexagram_index("65"), None);
    }
}
