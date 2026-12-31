use std::env;
use std::process;

mod hexagram_texts;

const TAIJI_SYMBOL: char = '\u{262F}';

/// Represents one of the Eight Trigrams (Bagua).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Trigram {
    name: char,
    pinyin: &'static str,
    symbol: char,
    nature: char,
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
        symbol: '\u{2630}', // ☰
        nature: '\u{5929}', // 天
    },
    Trigram {
        name: '\u{5764}',   // 坤
        pinyin: "kun",
        symbol: '\u{2637}', // ☷
        nature: '\u{5730}', // 地
    },
    Trigram {
        name: '\u{9707}',   // 震
        pinyin: "zhen",
        symbol: '\u{2633}', // ☳
        nature: '\u{96F7}', // 雷
    },
    Trigram {
        name: '\u{5DFD}',   // 巽
        pinyin: "xun",
        symbol: '\u{2634}', // ☴
        nature: '\u{98CE}', // 风
    },
    Trigram {
        name: '\u{574E}',   // 坎
        pinyin: "kan",
        symbol: '\u{2635}', // ☵
        nature: '\u{6C34}', // 水
    },
    Trigram {
        name: '\u{79BB}',   // 离
        pinyin: "li",
        symbol: '\u{2632}', // ☲
        nature: '\u{706B}', // 火
    },
    Trigram {
        name: '\u{826E}',   // 艮
        pinyin: "gen",
        symbol: '\u{2636}', // ☶
        nature: '\u{5C71}', // 山
    },
    Trigram {
        name: '\u{5151}',   // 兑
        pinyin: "dui",
        symbol: '\u{2631}', // ☱
        nature: '\u{6CFD}', // 泽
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

fn run() -> Result<(), String> {
    let Some(opts) = parse_args(env::args().skip(1))? else {
        return Ok(());
    };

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

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
