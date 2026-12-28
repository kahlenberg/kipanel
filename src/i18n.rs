//! Language selection and translations for KiPanel.
//! The preference is stored globally (not in the per-board settings file) so the chosen
//! language applies to every board.

use serde::{Deserialize, Serialize};
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum LangPref {
    /// Follow the operating system's UI language (Chinese if zh-*, otherwise English).
    #[default]
    System,
    English,
    Chinese,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Zh,
}

impl LangPref {
    pub const ALL: [LangPref; 3] = [LangPref::System, LangPref::English, LangPref::Chinese];

    pub fn resolve(self) -> Lang {
        match self {
            LangPref::Chinese => Lang::Zh,
            LangPref::English => Lang::En,
            LangPref::System => system_lang(),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LangPref::System => "Follow system",
            LangPref::English => "English",
            LangPref::Chinese => "中文",
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            LangPref::System => "跟随系统",
            LangPref::English => "English",
            LangPref::Chinese => "中文",
        }
    }
}

/// Detect the OS UI language. Windows: GetUserDefaultUILanguage (primary LANGID 0x04 = zh).
/// Other platforms: LANG / LC_ALL / LC_MESSAGES.
pub fn system_lang() -> Lang {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        if (lang_id & 0x3ff) == 0x04 {
            return Lang::Zh;
        }
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Ok(val) = std::env::var(var) {
            let v = val.to_lowercase();
            if v.starts_with("zh") || v.contains("_zh") || v.contains("-zh") {
                return Lang::Zh;
            }
        }
    }
    Lang::En
}

/// Global preferences file, independent of any board / project.
pub fn prefs_path() -> Option<std::path::PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(std::path::PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::var_os("HOME")
        .map(|h| std::path::PathBuf::from(h).join(".config"));
    base.map(|d| d.join("KiPanel").join("preferences.json"))
}

/// Contents of preferences.json. Older releases stored just the language string
/// (`"Chinese"`); that form is still accepted on read and upgraded on the next write.
#[derive(Serialize, Deserialize, Default)]
struct PrefsFile {
    #[serde(default)]
    language: LangPref,
    /// 3D component visibility bar starts collapsed
    #[serde(default)]
    comp_bar_collapsed: bool,
}

fn parse_prefs(s: &str) -> PrefsFile {
    if let Ok(f) = serde_json::from_str::<PrefsFile>(s) {
        return f;
    }
    // legacy: a bare language string
    PrefsFile { language: serde_json::from_str::<LangPref>(s).unwrap_or_default(), comp_bar_collapsed: false }
}

fn read_prefs() -> PrefsFile {
    let Some(p) = prefs_path() else { return PrefsFile::default() };
    let Ok(s) = std::fs::read_to_string(p) else { return PrefsFile::default() };
    parse_prefs(&s)
}

fn write_prefs(f: &PrefsFile) {
    let Some(p) = prefs_path() else { return };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(s) = serde_json::to_string_pretty(f) {
        let _ = std::fs::write(&p, s);
    }
}

pub fn load_pref() -> LangPref {
    read_prefs().language
}

pub fn save_pref(pref: LangPref) {
    let mut f = read_prefs();
    f.language = pref;
    write_prefs(&f);
}

pub fn load_comp_bar_collapsed() -> bool {
    read_prefs().comp_bar_collapsed
}

pub fn save_comp_bar_collapsed(v: bool) {
    let mut f = read_prefs();
    f.comp_bar_collapsed = v;
    write_prefs(&f);
}

thread_local! {
    static ACTIVE: Cell<Lang> = const { Cell::new(Lang::En) };
}

pub fn set_active(lang: Lang) {
    ACTIVE.with(|a| a.set(lang));
}

pub fn active() -> Lang {
    ACTIVE.with(|a| a.get())
}

/// `format!` requires a string literal, so dynamic UI messages use this macro
/// to pick the English or Chinese format literal before formatting.
#[macro_export]
macro_rules! fmt_tr {
    ("File mode  ·  {stem}  ·  board {:.2} × {:.2} mm" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("文件模式  ·  {stem}  ·  板子 {:.2} × {:.2} mm" $(, $($arg)*)?)
        } else {
            format!("File mode  ·  {stem}  ·  board {:.2} × {:.2} mm" $(, $($arg)*)?)
        }
    };
    ("  ·  圆形板 Ø {:.2} mm" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("  ·  圆形板 Ø {:.2} mm" $(, $($arg)*)?)
        } else {
            format!("  ·  Round board Ø {:.2} mm" $(, $($arg)*)?)
        }
    };
    ("KiCad {ver}: no board open in PCB editor" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("KiCad {ver}：PCB 编辑器中没有打开的板子" $(, $($arg)*)?)
        } else {
            format!("KiCad {ver}: no board open in PCB editor" $(, $($arg)*)?)
        }
    };
    ("\n⚠ {} open outline segment(s)" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("\n⚠ {} 条未闭合轮廓线段" $(, $($arg)*)?)
        } else {
            format!("\n⚠ {} open outline segment(s)" $(, $($arg)*)?)
        }
    };
    ("\n⚠ {} separate outline(s) outside the main board ignored" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("\n⚠ {} 条主板外的独立轮廓已忽略" $(, $($arg)*)?)
        } else {
            format!("\n⚠ {} separate outline(s) outside the main board ignored" $(, $($arg)*)?)
        }
    };
    ("⚠ Settings not saved: {e}" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("⚠ 设置未保存：{e}" $(, $($arg)*)?)
        } else {
            format!("⚠ Settings not saved: {e}" $(, $($arg)*)?)
        }
    };
    ("✔ Preset applied: {}" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("✔ 已应用预设：{}" $(, $($arg)*)?)
        } else {
            format!("✔ Preset applied: {}" $(, $($arg)*)?)
        }
    };
    ("✔ {} setting(s) adjusted" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("✔ 已调整 {} 项设置" $(, $($arg)*)?)
        } else {
            format!("✔ {} setting(s) adjusted" $(, $($arg)*)?)
        }
    };
    ("⚠ Export failed: {e}" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("⚠ 导出失败：{e}" $(, $($arg)*)?)
        } else {
            format!("⚠ Export failed: {e}" $(, $($arg)*)?)
        }
    };
    ("✔ DRC: no errors, {} warning(s)" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("✔ DRC：无错误，{} 条警告" $(, $($arg)*)?)
        } else {
            format!("✔ DRC: no errors, {} warning(s)" $(, $($arg)*)?)
        }
    };
    ("⚠ DRC: {} error(s), {} unconnected, {} warning(s)" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("⚠ DRC：{} 个错误，{} 处未连接，{} 条警告" $(, $($arg)*)?)
        } else {
            format!("⚠ DRC: {} error(s), {} unconnected, {} warning(s)" $(, $($arg)*)?)
        }
    };
    ("⚠ Image written, but it could not be shown: {e}" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("⚠ 图片已写出，但无法显示：{e}" $(, $($arg)*)?)
        } else {
            format!("⚠ Image written, but it could not be shown: {e}" $(, $($arg)*)?)
        }
    };
    ("… and {} more, see the report file" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("… 另有 {} 条，详见报告文件" $(, $($arg)*)?)
        } else {
            format!("… and {} more, see the report file" $(, $($arg)*)?)
        }
    };
    ("🔧 Adjusted {} setting(s)" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("🔧 已调整 {} 项设置" $(, $($arg)*)?)
        } else {
            format!("🔧 Adjusted {} setting(s)" $(, $($arg)*)?)
        }
    };
    ("⚠ Checks — {errors} problem(s), {notes} note(s)" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("⚠ 检查 — {errors} 个问题，{notes} 条提示" $(, $($arg)*)?)
        } else {
            format!("⚠ Checks — {errors} problem(s), {notes} note(s)" $(, $($arg)*)?)
        }
    };
    ("Checks — {notes} note(s)" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("检查 — {notes} 条提示" $(, $($arg)*)?)
        } else {
            format!("Checks — {notes} note(s)" $(, $($arg)*)?)
        }
    };
    ("⬇  Export panel   ({errors} problem{})" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("⬇  导出拼版   （{errors} 个问题{}）" $(, $($arg)*)?)
        } else {
            format!("⬇  Export panel   ({errors} problem{})" $(, $($arg)*)?)
        }
    };
    ("Write the panel file  ·  {MOD_KEY}+E" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("写出拼版文件  ·  {MOD_KEY}+E" $(, $($arg)*)?)
        } else {
            format!("Write the panel file  ·  {MOD_KEY}+E" $(, $($arg)*)?)
        }
    };
    ("Components not shown: {}" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("元件未显示：{}" $(, $($arg)*)?)
        } else {
            format!("Components not shown: {}" $(, $($arg)*)?)
        }
    };
    ("Components not shown (graphics driver): {}" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("元件未显示（显卡驱动）：{}" $(, $($arg)*)?)
        } else {
            format!("Components not shown (graphics driver): {}" $(, $($arg)*)?)
        }
    };
    ("The 3D view is switched off for panels with more than {OUTLINE_PREVIEW_MAX} boards." $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("拼版超过 {OUTLINE_PREVIEW_MAX} 块板时已关闭 3D 视图。" $(, $($arg)*)?)
        } else {
            format!("The 3D view is switched off for panels with more than {OUTLINE_PREVIEW_MAX} boards." $(, $($arg)*)?)
        }
    };
    ("Panel {:.2} × {:.2} mm  ·  {} boards" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("拼版 {:.2} × {:.2} mm  ·  {} 块板" $(, $($arg)*)?)
        } else {
            format!("Panel {:.2} × {:.2} mm  ·  {} boards" $(, $($arg)*)?)
        }
    };
    ("Text {}" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("文字 {}" $(, $($arg)*)?)
        } else {
            format!("Text {}" $(, $($arg)*)?)
        }
    };
    ("{full}\n\nClick to show in folder" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("{full}\n\n点击在文件夹中显示" $(, $($arg)*)?)
        } else {
            format!("{full}\n\nClick to show in folder" $(, $($arg)*)?)
        }
    };
    ("Panel {:.2} × {:.2} × {:.2} mm  ·  {} boards  ·  {}" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("拼版 {:.2} × {:.2} × {:.2} mm  ·  {} 块板  ·  {}" $(, $($arg)*)?)
        } else {
            format!("Panel {:.2} × {:.2} × {:.2} mm  ·  {} boards  ·  {}" $(, $($arg)*)?)
        }
    };
    ("▾ 3D components · {} hidden" $(, $($arg:tt)*)?) => {
        if $crate::i18n::active() == $crate::i18n::Lang::Zh {
            format!("▾ 3D 元件 · {} 类隐藏" $(, $($arg)*)?)
        } else {
            format!("▾ 3D components · {} hidden" $(, $($arg)*)?)
        }
    };
    ($fmt:literal $(, $($arg:tt)*)?) => { format!($fmt $(, $($arg)*)?) };
}

/// Translate a UI string. Unknown keys simply pass through in English.
pub fn tr(key: &'static str) -> &'static str {
    let lang = ACTIVE.with(|a| a.get());
    if lang == Lang::Zh {
        if let Some(v) = zh(key) {
            return v;
        }
    }
    key
}

macro_rules! zh_table {
    ($($en:expr => $zh:expr,)*) => {
        fn zh(key: &str) -> Option<&'static str> {
            match key {
                $( $en => Some($zh), )*
                _ => None,
            }
        }
    };
}

zh_table! {
    // --- top toolbar / status ---
    "⟳  Reload board" => "⟳  重新加载板子",
    "Read the board again from KiCad (includes unsaved changes)" => "从 KiCad 重新读取板子（包含未保存的修改）",
    "Fit view" => "适应视图",
    "★  Start from preset…" => "★  从预设开始…",
    "Fill all settings with a proven combination. Rows, columns, rotation and file settings are kept." => "用经过验证的参数组合填充所有设置；保留行列数、旋转角和文件设置。",
    "Ready" => "就绪",
    "Show in folder" => "在文件夹中显示",
    "File mode" => "文件模式",
    "board {:.2} × {:.2} mm" => "板子 {:.2} × {:.2} mm",
    "圆形板 Ø {:.2} mm" => "圆形板 Ø {:.2} mm",
    "no board open in PCB editor" => "PCB 编辑器中没有打开的板子",
    "open outline segment(s)" => "条未闭合轮廓线段",
    "separate outline(s) outside the main board ignored" => "条主板外的独立轮廓已忽略",
    "Settings" => "设置",
    "Preferences" => "首选项",
    "Language" => "语言",
    "Follow system" => "跟随系统",
    "Close" => "关闭",
    "System language" => "系统语言",
    "Choose the interface language. The choice is saved globally and applies to all boards." => "选择界面语言。该设置全局保存，对所有板子生效。",

    // --- 3D view ---
    "2D" => "2D",
    "3D" => "3D",
    "Flat view" => "平面视图",
    "Rotatable 3D view of the panel with the components of your board. The components are fetched from KiCad once per board, which takes a few seconds; until then the bare panel is shown." => "可旋转的 3D 拼版视图，包含板子元件。每张板首次打开时会从 KiCad 导出元件，需数秒；在此之前仅显示裸板。",
    "3D 元件" => "3D 元件",
    "全部" => "全部",
    "全隐" => "全隐",
    "Show all types of 3D components" => "显示所有类型的 3D 元件",
    "Hide all types of 3D components" => "隐藏所有类型的 3D 元件",
    "drag = rotate  ·  right-drag or Shift+drag = move  ·  wheel = zoom  ·  double-click = reset" => "拖动 = 旋转  ·  右键拖动或 Shift+拖动 = 平移  ·  滚轮 = 缩放  ·  双击 = 重置",
    "drag = pan  ·  wheel = zoom  ·  double-click = fit" => "拖动 = 平移  ·  滚轮 = 缩放  ·  双击 = 适应视图",
    "The 3D view is switched off for panels with more than {OUTLINE_PREVIEW_MAX} boards." => "拼版超过 {OUTLINE_PREVIEW_MAX} 块板时已关闭 3D 视图。",
    "Components not shown: {}" => "元件未显示：{}",
    "Components not shown (graphics driver): {}" => "元件未显示（显卡驱动）：{}",
    "Panel {:.2} × {:.2} mm  ·  {} boards" => "拼版 {:.2} × {:.2} mm  ·  {} 块板",
    "No board loaded" => "未加载板子",

    // --- section titles & help ---
    "Layout" => "布局",
    "How many copies of the board, and the distance between them. For V-cut separation use 0 mm spacing; for tabs / mousebites typically 2–3 mm." => "板子复制数量与间距。V-cut 分离时使用 0 mm 间距；连接桥 / 鼠标咬合通常用 2–3 mm。",
    "Frame / rails" => "边框 / 工艺边",
    "Extra material around the boards. Assembly lines need rails (typically ≥ 5 mm) for conveyor transport, tooling holes and fiducials." => "板子周围的额外材料。贴片产线需要工艺边（通常 ≥ 5 mm）用于传输、定位孔和基准点。",
    "Separation" => "分离方式",
    "How boards are broken out of the panel.\n• V-cut: scored grooves top+bottom, straight lines across the whole panel, needs 0 mm spacing.\n• Mousebites: tabs with a row of small holes, break cleanly; works for any shape.\n• Tabs only: solid tabs, removed with a cutter / depaneling tool." => "如何将板子从拼版上分拆。\n• V-cut：上下两面 V 形槽，贯穿整块拼版，需 0 mm 间距。\n• 鼠标咬合：带一排小孔的连接桥，折断干净，适用于任意外形。\n• 仅连接桥：实心连接桥，需用铣刀 / 分板机切除。",
    "Tooling holes & fiducials" => "定位孔与基准点",
    "For SMT assembly. Tooling holes locate the panel on the machine, fiducials are copper dots the pick-and-place camera aligns to. 3 = asymmetric pattern (panel can't be loaded rotated). Both sit on the rails." => "用于 SMT 贴片。定位孔将拼版固定在设备上，基准点是贴片机相机对准用的铜点。3 = 非对称分布（防止拼版装反）。两者都位于工艺边上。",
    "Fiducials" => "基准点",
    "Holes" => "孔",
    "Text" => "文字",
    "Text rails" => "文字工艺边",
    "Copper" => "铜",
    "Tooling" => "定位",
    "Settings file" => "设置文件",
    "Advanced" => "高级选项",

    // --- layout fields ---
    "Columns" => "列数",
    "Number of boards side by side (X)" => "水平方向（X）并排的板子数量",
    "Rows" => "行数",
    "Number of boards stacked (Y)" => "垂直方向（Y）堆叠的板子数量",
    "Column spacing" => "列间距",
    "Gap between board edges of neighbouring columns" => "相邻列板边之间的距离",
    "Row spacing" => "行间距",
    "Gap between board edges of neighbouring rows" => "相邻行板边之间的距离",
    "Board rotation" => "板子旋转",
    "Flip boards 180°" => "每隔一块翻转 180°",
    "Turn every other board upside down, e.g. so connectors or odd-shaped edges face each other." => "每隔一块板子上下翻转，例如让连接器或异形边相对。",
    "Extra: 2nd column gap" => "附加：第 2 列间距",
    "Added to every second gap between columns (may be negative). Useful with flipped boards, where the gaps alternate." => "加到每隔一个列间距上（可为负值）。适用于翻转板子时间距交替的情况。",
    "Extra: 2nd row gap" => "附加：第 2 行间距",
    "Added to every second gap between rows (may be negative)" => "加到每隔一个行间距上（可为负值）",
    "Backbone in col. gaps" => "列间隙加强筋",
    "A solid bar in the middle of the gaps between columns; boards are tabbed to it instead of to each other. Makes large panels stiffer. 0 = none. The spacing must be wider than the bar." => "列间隙中间的实心加强条；板子通过连接桥连到加强条而非彼此相连，可提高大拼版刚度。0 = 无。间距须大于加强条宽度。",
    "Backbone in row gaps" => "行间隙加强筋",
    "A solid bar in the middle of the gaps between rows. 0 = none." => "行间隙中间的实心加强条。0 = 无。",
    "Backbone every N gaps" => "每 N 个间隙加加强筋",
    "1 = a backbone in every gap, 2 = in every second gap, …" => "1 = 每个间隙都有加强条，2 = 每隔一个间隙，…",

    // --- frame / rails fields ---
    "Rail width" => "工艺边宽度",
    "Width of each rail / frame bar" => "每条工艺边 / 边框条的宽度",
    "Gap to boards" => "与板子的间隙",
    "Distance between rail and board edges (0 for V-cut)" => "工艺边与板边的距离（V-cut 填 0）",
    "Min panel width" => "最小拼版宽度",
    "Rails grow until the panel is at least this wide (0 = off). Fabs often require ≥ 70 mm for V-cut panels." => "工艺边自动加宽直到拼版达到该宽度（0 = 关闭）。V-cut 拼版厂家通常要求 ≥ 70 mm。",
    "Min panel height" => "最小拼版高度",
    "Rails grow until the panel is at least this high (0 = off)" => "工艺边自动加高直到拼版达到该高度（0 = 关闭）",
    "Max panel width" => "最大拼版宽度",
    "Checks shows a problem if the panel gets wider than this (0 = off). Use your fab's or assembler's limit." => "拼版超过该宽度时检查会报警（0 = 关闭）。请填写板厂或贴片厂的限制。",
    "Max panel height" => "最大拼版高度",
    "Checks shows a problem if the panel gets higher than this (0 = off)" => "拼版超过该高度时检查会报警（0 = 关闭）",
    "Panel corners" => "拼版边角",
    "Square" => "直角",
    "Chamfer" => "倒角",
    "Round" => "圆角",
    "Shape of the four outer panel corners. Rounded or chamfered corners do not catch in conveyors and packaging." => "拼版四个外角的形状。圆角或倒角不易卡在传送带和包装中。",
    "Corner size" => "边角尺寸",
    "Chamfer length / corner radius" => "倒角长度 / 圆角半径",
    "Fill rails with copper" => "工艺边铺铜",
    "Solid copper on both sides of the rails. Evens out plating and makes thin panels stiffer. Kept clear of holes, fiducials and V-cuts." => "工艺边双面实心铺铜，可均衡电镀并增加薄板刚度；自动避让孔、基准点和 V-cut 线。",
    "Copper clearance" => "铜皮间距",
    "Distance of the copper from the panel edge, holes, fiducials and V-cut lines" => "铜皮与拼版边缘、孔、基准点和 V-cut 线的距离",

    // --- separation fields ---
    "V-cut lines are placed on every board edge that lies on the board's bounding box. Orange = OK, red = crosses a board." => "V-cut 线放置在位于板子外接矩形上的每条板边。橙色 = 正常，红色 = 穿过板子。",
    "Set all spacings to 0 mm" => "将所有间距设为 0 mm",
    "Extend past edge" => "超出边缘长度",
    "V-cut lines are drawn this far beyond the panel edge, so they are easy to see in the fab drawing" => "V-cut 线超出拼版边缘的长度，便于在板厂图纸中辨认",
    "Tab width" => "连接桥宽度",
    "Width of each tab along the board edge" => "沿板边的连接桥宽度",
    "Tabs top/bottom" => "上/下边连接桥数",
    "Tabs per top and per bottom board edge" => "上边和下边各自的连接桥数量",
    "Tabs left/right" => "左/右边连接桥数",
    "Tabs per left and per right board edge" => "左边和右边各自的连接桥数量",
    "Tab every" => "连接桥间距",
    "Distance between tabs. The number of tabs per edge follows from the edge length." => "连接桥之间的距离；每条边的桥数由边长自动决定。",
    "Hole Ø" => "孔径 Ø",
    "Mousebite drill diameter (NPTH). 0.5 mm is common." => "鼠标咬合孔直径（NPTH），常用 0.5 mm。",
    "Hole pitch" => "孔距",
    "Center-to-center distance of the holes. Web between holes = pitch − Ø." => "孔中心距；孔间连接宽度 = 孔距 − 孔径。",
    "Offset into board" => "向板内偏移",
    "Hole centers are moved this far into the board, so the broken edge stays inside the outline (no burr)." => "孔中心向板内移动的距离，使折断边位于轮廓内（无毛刺）。",
    "Router Ø" => "铣刀直径 Ø",
    "Fab's milling bit diameter. Gaps between boards must be at least this wide. JLC/PCBWay: ~1.6–2.0 mm." => "板厂铣刀直径；板间间隙不得小于该值。嘉立创/PCBWay 约 1.6–2.0 mm。",
    "Place tabs by" => "连接桥排布方式",
    "Count" => "按数量",
    "Distance" => "按间距",
    "Count: a fixed number of tabs per edge. Distance: one tab every … mm, so long edges get more tabs." => "按数量：每条边固定桥数。按间距：每隔 … mm 一个桥，长边自动增多。",
    "Tab width left/right" => "左/右边连接桥宽度",
    "Width of the tabs on the left and right board edges, if it should differ from the top / bottom tabs" => "左右板边的连接桥宽度，可与上下边不同",
    "Holes past tab" => "孔行超出桥长",
    "The hole row is continued this far beyond both ends of the tab, so the break does not tear into the board edge" => "孔行向连接桥两端额外延伸的长度，防止撕裂到板边",
    "Round inner corners" => "内角圆角",
    "Rounds all inner corners of the panel outline with this radius, as the router bit will do (use half the router Ø). 0 = keep sharp corners." => "按铣刀实际加工效果将拼版内角倒圆（取铣刀半径）。0 = 保留尖角。",
    "Tooling holes" => "定位孔",
    "Tooling hole diameter. JLCPCB uses 1.152 mm, many others 1.5–3 mm." => "定位孔直径。嘉立创用 1.152 mm，其他厂家多为 1.5–3 mm。",
    "Distance from corner" => "距角距离",
    "Hole center distance from the panel corner along the rail. Across the rail the hole is centered." => "孔中心沿工艺边距拼版角的距离；工艺边宽度方向居中。",
    "Plated (PTH) instead of NPTH" => "沉铜孔（PTH）而非非金属化孔（NPTH）",
    "Copper Ø" => "铜点直径 Ø",
    "Exposed copper dot diameter (typ. 1 mm)" => "露铜基准点直径（通常 1 mm）",
    "Mask opening Ø" => "阻焊开窗 Ø",
    "Solder mask clearance around the dot (typ. 2× copper)" => "基准点周围阻焊开窗尺寸（通常为铜点的 2 倍）",
    "Fiducial center distance from the panel corner along the rail" => "基准点中心沿工艺边距拼版角的距离",
    "Fid side" => "基准点位置",
    "Fiducial side of the panel" => "基准点所在的拼版面",
    "Front" => "正面",
    "Back" => "背面",
    "Both" => "双面",

    // --- text / holes / output fields ---
    "Where to place the panel text" => "拼版文字放置位置",
    "None" => "无",
    "Top rail" => "上工艺边",
    "Bottom rail" => "下工艺边",
    "Free space" => "空白区域",
    "Add text" => "添加文字",
    "Text {}" => "文字 {}",
    "Delete" => "删除",
    "Content" => "内容",
    "Font size" => "字号",
    "Thickness" => "线宽",
    "Position" => "位置",
    "Align" => "对齐",
    "Left" => "左",
    "Center" => "居中",
    "Right" => "右",
    "Automatic mounting holes" => "自动安装孔",
    "Hole count" => "孔数量",
    "Hole diameter" => "孔径",
    "Hole offset" => "孔偏移",
    "Output" => "输出",
    "Output directory" => "输出目录",
    "Output postfix" => "输出文件名后缀",
    "Panel settings are stored as JSON and loaded automatically when you open this board again. Empty = <project>/<board>.kipanel.json." => "拼版设置以 JSON 保存，再次打开该板子时自动加载。留空 = <工程>/<板子>.kipanel.json。",
    "File" => "文件",
    "Where 'Save settings' writes" => "“保存设置”写入的位置",
    "Browse…" => "浏览…",
    "Panel file" => "拼版文件",

    // --- actions / checks / notices ---
    "Checks — no problems" => "检查 — 无问题",
    "Checks — {notes} note(s)" => "检查 — {notes} 条提示",
    "⚠ Checks — {errors} problem(s), {notes} note(s)" => "⚠ 检查 — {errors} 个问题，{notes} 条提示",
    "🔧  Fix automatically" => "🔧  自动修复",
    "Adjusts the settings so the problems below go away: wider gaps or rails, narrower tabs, moved holes, fiducials and texts, …\nYou see what was changed and can undo it." => "自动调整设置以消除下方问题：加大间距或工艺边、缩窄连接桥、移动孔/基准点/文字等。\n可查看改动并撤销。",
    "🔧 Adjusted {} setting(s)" => "🔧 已调整 {} 项设置",
    "Keep the changes and hide this list" => "保留改动并隐藏此列表",
    "Undo" => "撤销",
    "Put all settings back as they were before the fix" => "将全部设置恢复到自动修复之前",
    "✔ Automatic fix undone" => "✔ 已撤销自动修复",
    "⬇  Export panel" => "⬇  导出拼版",
    "⬇  Export panel   ({errors} problem{})" => "⬇  导出拼版   （{errors} 个问题{}）",
    "Write the panel file  ·  {MOD_KEY}+E" => "写出拼版文件  ·  {MOD_KEY}+E",
    "💾  Save settings" => "💾  保存设置",
    "💾  Save settings *" => "💾  保存设置 *",
    "📂  Load settings…" => "📂  加载设置…",
    "Open in KiCad" => "在 KiCad 中打开",
    "Open the last exported panel in the PCB editor" => "在 PCB 编辑器中打开上次导出的拼版",
    "Unsaved changes  ·  " => "有未保存的改动  ·  ",
    "✔ Settings saved" => "✔ 设置已保存",
    "⚠ Settings not saved: {e}" => "⚠ 设置未保存：{e}",
    "✔ Settings loaded" => "✔ 设置已加载",
    "✔ Preset applied: {}" => "✔ 已应用预设：{}",
    "✔ Export ready: {}" => "✔ 导出完成：{}",
    "⚠ Export failed: {e}" => "⚠ 导出失败：{e}",
    "✔ {} setting(s) adjusted" => "✔ 已调整 {} 项设置",
    "✔ DRC: no errors, {} warning(s)" => "✔ DRC：无错误，{} 条警告",
    "⚠ DRC: {} error(s), {} unconnected, {} warning(s)" => "⚠ DRC：{} 个错误，{} 处未连接，{} 条警告",
    "⚠ Image written, but it could not be shown: {e}" => "⚠ 图片已写出，但无法显示：{e}",
    "Run DRC" => "运行 DRC",
    "DRC" => "DRC",
    "Render" => "渲染",
    "Save image" => "保存图片",
    "… and {} more, see the report file" => "… 另有 {} 条，详见报告文件",
    "Click to show in folder" => "点击在文件夹中显示",
    "Problem" => "问题",
    "Note" => "提示",
    "+  Add text" => "+  添加文字",
    "Bottom" => "背面",
    "Bottom left" => "左下角",
    "Browse" => "浏览…",
    "Character height" => "字符高度",
    "Drill / place origin" => "钻孔 / 贴片原点",
    "End" => "终点",
    "Export the panel as a 3D model file next to the panel file. Large panels can take a few minutes." => "将拼版导出为 3D 模型文件并放在拼版文件旁。大拼版可能需要几分钟。",
    "Fiducial center distance from the outer panel edge, across the rail. 0 = centered on the rail." => "基准点中心沿工艺边宽度方向距拼版外边缘的距离。0 = 在工艺边居中。",
    "Fiducials: from edge" => "基准点：距边距离",
    "File name postfix" => "文件名后缀",
    "Fit page size to the panel" => "使页面尺寸适应拼版",
    "High quality (slow)" => "高质量（较慢）",
    "Hole center distance from the outer panel edge, across the rail. 0 = centered on the rail." => "孔中心沿工艺边宽度方向距拼版外边缘的距离。0 = 在工艺边居中。",
    "Holes: from edge" => "孔：距边距离",
    "Keep" => "保留",
    "Keeps design rules and net classes for DRC on the panel." => "在拼版中保留设计规则和网络类别以供 DRC 检查。",
    "KiPanel" => "KiPanel",
    "Layer" => "层",
    "Layer for V-cut lines. Tell your fab which layer it is (JLC: note in the order)." => "V-cut 线所在图层。请告知板厂该图层（嘉立创：下单时备注）。",
    "Line thickness" => "线宽",
    "Line width of the panel outline on Edge.Cuts" => "Edge.Cuts 上拼版轮廓线的宽度",
    "Marks in the preview show where. Most findings come from the board itself: fix them there, reload and export again." => "预览中的标记指出了问题位置。多数问题源自原板：请在原板中修复后重新加载并导出。",
    "Moves the drill / place file origin and the grid origin to a panel corner. Assembly houses usually want bottom left." => "将钻孔 / 贴片文件原点和网格原点移到拼版角上。贴片厂通常要求左下角。",
    "Nothing here can be fixed automatically — see the Checks list for what to change by hand." => "没有可自动修复的问题 — 请查看“检查”列表手动调整。",
    "OK" => "确定",
    "Open in KiCad after export" => "导出后在 KiCad 中打开",
    "Outline line width" => "轮廓线宽",
    "Output file" => "输出文件",
    "Panel position" => "拼版位置",
    "Panel text" => "拼版文字",
    "Position on rail" => "工艺边上的位置",
    "Rail" => "工艺边",
    "Remove this text" => "删除此文字",
    "Render the exported panel in 3D and save it as a PNG next to the panel file" => "将导出的拼版渲染为 3D 图片并保存为拼版文件旁的 PNG",
    "Report" => "报告",
    "Run KiCad's design rule check on the exported panel and list what it finds.\nIt checks the exported file: export again after changing settings." => "对导出的拼版运行 KiCad DRC 并列出结果。\n检查的是导出文件：修改设置后需重新导出。",
    "Save a copy as…" => "另存副本…",
    "Saves to" => "保存至",
    "Sets a custom page size around the panel, with the panel position as margin. Otherwise the page of your board is kept." => "为拼版设置自定义页面尺寸，以拼版位置作为边距；否则沿用原板页面。",
    "Shift along rail" => "沿工艺边偏移",
    "Side" => "位置",
    "Silkscreen, copper or solder mask. Text on back layers (B.…) is mirrored, so it reads correctly from the back." => "丝印、铜层或阻焊层。背面层（B.…）的文字会自动镜像，从背面看为正向。",
    "Start" => "起点",
    "Start / End: distance from that end of the rail. Center: shift away from the middle." => "起点 / 终点：距工艺边该端的距离。居中：相对中点的偏移量。",
    "Stroke width of the letters. 0 = automatic (15 % of the height)." => "文字笔画线宽。0 = 自动（字高的 15%）。",
    "Text height" => "文字高度",
    "Text on the left / right rail is turned by 90° (reads from bottom to top)." => "左右工艺边上的文字会旋转 90°（从下往上读）。",
    "Top" => "正面",
    "Top left" => "左上角",
    "Top-left corner of the panel on the KiCad page" => "拼版在 KiCad 页面上的左上角位置",
    "Up to 4 texts on the rails, e.g. version / date, or JLCJLCJLCJLC to mark where JLC prints its order number.\nPlaceholders: {date} {board} {rows} {cols} {count} {width} {height}" => "工艺边上最多 4 行文字，例如版本号 / 日期，或用 JLCJLCJLCJLC 标记嘉立创打印订单号的位置。\n占位符：{date} {board} {rows} {cols} {count} {width} {height}",
    "V-cut layer" => "V-cut 图层",
    "Where the panel is written. Empty folder = <project>/panel. Relative paths are relative to the project folder. Edge.Cuts becomes the panel outline." => "拼版文件写出位置。目录留空 = <工程>/panel。相对路径相对于工程目录。Edge.Cuts 将作为拼版外轮廓。",
    "…" => "…",
    "⚠ Export the panel first" => "⚠ 请先导出拼版",
    "✔ Checks — no problems" => "✔ 检查 — 无问题",
    "✔ KiCad found no problems in the panel." => "✔ KiCad 未在拼版中发现问题。",
    "🗑" => "🗑",
    "Through-hole" => "通孔",
    "SMD" => "贴片",
    "Virtual" => "虚拟",
    "Outside POS" => "POS外",
    "DNP" => "DNP",
    "Through-hole models: show / hide 3D models of THT footprints" => "通孔模型：点击显示 / 隐藏通孔（THT）封装的 3D 元件",
    "SMD models: show / hide 3D models of surface-mount footprints" => "贴片模型：点击显示 / 隐藏贴片（SMD）封装的 3D 元件",
    "Virtual models: show / hide 3D models of virtual / board-only footprints" => "虚拟 / 虚设模型：点击显示 / 隐藏虚拟（virtual / board_only）封装的 3D 元件",
    "Outside POS: show / hide 3D models of footprints excluded from position files" => "POS 文件外的模型：点击显示 / 隐藏排除出 POS 文件的封装 3D 元件",
    "DNP models: show / hide 3D models of footprints marked Do Not Populate" => "标记为 DNP 的模型：点击显示 / 隐藏标记为 DNP 的封装 3D 元件",
    "Rails top / bottom" => "上 / 下工艺边",
    "Rails left / right" => "左 / 右工艺边",
    "Full frame" => "完整边框",
    "Every 2nd column" => "每隔一列",
    "Every 2nd row" => "每隔一行",
    "Checkerboard" => "棋盘交错",
    "Left rail" => "左工艺边",
    "Right rail" => "右工艺边",
    "Mousebites + rails (for assembly)" => "鼠标咬合 + 工艺边（贴片用）",
    "V-cut + rails (for assembly)" => "V-cut + 工艺边（贴片用）",
    "V-cut, no rails (bare boards)" => "V-cut，无工艺边（裸板）",
    "Mousebites, no rails (bare boards)" => "鼠标咬合，无工艺边（裸板）",
    "3 (asymmetric)" => "3 个（非对称）",
    "4 (all corners)" => "4 个（全部四角）",
    "V-cut (scored lines)" => "V-cut（V 形槽）",
    "Tabs + mousebites" => "连接桥 + 鼠标咬合",
    "Tabs only (break / cut)" => "仅连接桥（折断 / 切割）",
    "Panel" => "拼版",
    "✔  Check (DRC)" => "✔  检查 (DRC)",
    "3D picture  ⏷" => "3D 图片  ⏷",
    "3D model  ⏷" => "3D 模型  ⏷",
    "✔ 3D model saved" => "✔ 3D 模型已保存",
    "3D picture of the panel" => "拼版 3D 图片",
    "Open a board in the KiCad PCB editor (API server enabled), then press “Reload board”." => "在 KiCad PCB 编辑器中打开板子（启用 API 服务），然后按“重新加载板子”。",
    "⏳ Fetching the components from KiCad…" => "⏳ 正在从 KiCad 导出元件…",
    "top side" => "正面",
    "bottom side" => "背面",
    "3D components" => "3D 元件",
    "All" => "全部",
    "Hide all" => "全隐",
    "Show all 3D component types" => "显示所有类型的 3D 元件",
    "Hide all 3D component types" => "隐藏所有类型的 3D 元件",
    "Show the 3D component visibility bar" => "展开 3D 元件显示控件",
    "Hide the 3D component visibility bar" => "收起 3D 元件显示控件（避免遮挡预览）",
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_switch_changes_translation() {
        set_active(Lang::En);
        assert_eq!(tr("Layout"), "Layout");
        assert_eq!(tr("Outside POS"), "Outside POS");
        set_active(Lang::Zh);
        assert_eq!(tr("Layout"), "布局");
        assert_eq!(tr("Outside POS"), "POS外");
        set_active(Lang::En);
    }

    #[test]
    fn system_pref_follows_os() {
        assert_eq!(LangPref::System.resolve(), system_lang());
        assert_eq!(LangPref::English.resolve(), Lang::En);
        assert_eq!(LangPref::Chinese.resolve(), Lang::Zh);
    }

    #[test]
    fn prefs_accept_legacy_language_only() {
        let f = parse_prefs("\"Chinese\"");
        assert_eq!(f.language, LangPref::Chinese);
        assert!(!f.comp_bar_collapsed);
        assert_eq!(parse_prefs("not json").language, LangPref::System);
    }

    #[test]
    fn prefs_round_trip_with_collapsed_bar() {
        let json = serde_json::to_string(&PrefsFile { language: LangPref::English, comp_bar_collapsed: true }).unwrap();
        let f = parse_prefs(&json);
        assert_eq!(f.language, LangPref::English);
        assert!(f.comp_bar_collapsed);
        assert_eq!(serde_json::to_string(&f).unwrap(), json);
    }

    #[test]
    fn collapsed_chip_label_is_localized() {
        set_active(Lang::En);
        assert_eq!(crate::fmt_tr!("▾ 3D components · {} hidden", 2), "▾ 3D components · 2 hidden");
        set_active(Lang::Zh);
        assert_eq!(crate::fmt_tr!("▾ 3D components · {} hidden", 2), "▾ 3D 元件 · 2 类隐藏");
        set_active(Lang::En);
    }

}
