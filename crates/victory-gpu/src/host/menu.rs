//! The F1 settings menu, rendered with smooth anti-aliased Segoe UI / Consolas
//! text, 1px drop shadow, active-row highlight bar, and a refined Vice City palette.
//! Includes 100% of v2026.11.29.01 features: F2 advisor toggle, per-item descriptions,
//! CLEAR SHADER CACHE, GPU adapter picker, M&K key bindings, gamepad menu navigation,
//! GRAY SHADOW LIFT, FORCE 3X ON RTX 40, and Series S picture modes.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_DOWN, VK_ESCAPE, VK_F1, VK_LEFT, VK_RETURN, VK_RIGHT, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use super::font::{Canvas, bpp, glyph, theme};
use super::{Host, HostList, transition};

const ROWS: usize = 20;
const COLUMNS: u32 = 60;
const PRELOAD: usize = 0;
const CLEAR: usize = 1;
const RESET: usize = 2;
const EXPORT: usize = 3;
const IMPORT: usize = 4;
const CLOSE: usize = 5;
const SAVE_QUIT: usize = 6;
const SAVE_RESTART: usize = 7;
const SAVE_NEXT: usize = 8;
const IMPORT_NAME: usize = 56;
const SCENE_DRAWS: u64 = 100;
const UPLOADS: usize = 4;

const ABOUT_PRELOAD: [&str; 3] = [
    "预先编译全部着色器，然后重启游戏。",
    "需要一些时间，配置低时可能很久。",
    "以后更新本版本后可能需要重新预载。",
];
const ABOUT_CLEAR: [&str; 3] = [
    "删除已生成的着色器与管线，然后重启。",
    "之后首次启动可能缺少部分画面：",
    "再启动一次，或预载着色器。存档会保留。",
];
const CONFIRM_CLEAR: &str = "再按回车：保存、关闭游戏并清除着色器";
const ABOUT_EXPORT: [&str; 3] = [
    "在游戏文件夹的 SAVES 里生成存档压缩包，",
    "可把它发给别人分享。",
    "你的存档保持原样，不含游戏设置。",
];
const ABOUT_IMPORT: [&str; 3] = [
    "先把存档压缩包放进游戏文件夹的 SAVES，",
    "然后在这里按回车，从列表里",
    "选择它。游戏设置会保留。",
];
const PICK_TITLE: &str = "导入存档";
const PICK_HELP: &str = "上下选择   连按两次回车导入";
const PICK_NONE: &str = "还没有：请把存档压缩包放进游戏文件夹的 SAVES";
const PICK_BACK: &str = "返回设置";
const ABOUT_PICK: [&str; 3] = [
    "游戏文件夹内 SAVES 中的存档压缩包，最新的在前。",
    "连按两次回车：游戏用所选存档重启。",
    "原存档会先打包进 SAVES，因此不会丢失。",
];
const CONFIRM_IMPORT: &str = "再按回车：导入并重启游戏";
const CONFIRM_PRELOAD: &str = "再按回车：保存、关闭游戏并预载";

const FRAMEGEN: &str = "VICTORY_MENU_FRAMEGEN";
const UPSCALE: &str = "VICTORY_MENU_UPSCALE";
const ABOUT_FRAMEGEN_RESTART: [&str; 3] = [
    "开启帧生成需要重启：本次运行",
    "是在关闭状态下启动的。选保存并立即重启即可开启。",
    "之后可即时切换或关闭。",
];
const CONSOLE: &str = "VICTORY_MENU_CONSOLE";
const X_RES: &str = "VICTORY_MENU_RES";
const S_RES: &str = "VICTORY_MENU_S_RES";
const ABOUT_S_RES: [&str; 3] = [
    "游戏实际渲染的尺寸，画面为 1920x1080。",
    "由 AMD FSR 3 负责放大；尺寸越小越快。",
    "1113X626 更快，画质略软。",
];
const REPO: &str = "GITHUB.COM/TRUSTNO1-CODER/VICTORY-NVIDIA";
const ADAPTER: &str = "VICTORY_ADAPTER";
const BINDS: &str = "VICTORY_MENU_KEY_BINDINGS";
const BINDS_TITLE: &str = "按键绑定";
const BINDS_HELP: &str = "上下选择   按回车，再按一个键或鼠标键";
const BINDS_BACK: &str = "返回设置";
const BINDS_OFF: &str = "请先开启鼠标键盘支持并重启";
const ABOUT_BINDS: [&str; 3] = [
    "按下的键或鼠标键会替换该行按键。",
    "ESC 取消；左右键调整灵敏度。",
    "保存到 BINDINGS.INI 并立即生效。",
];

fn shown_name(name: &str) -> String {
    name.chars()
        .map(|c| c.to_ascii_uppercase())
        .map(|c| if c.is_ascii() && glyph(c as u8) != glyph(b'#') { c } else { '-' })
        .take(IMPORT_NAME)
        .collect()
}

struct Item {
    var: &'static str,
    label: &'static str,
    values: &'static [(&'static str, &'static str)],
    live: bool,
}

impl Item {
    fn values(&self) -> &'static [(&'static str, &'static str)] {
        if self.var == ADAPTER { adapters() } else { self.values }
    }
}

fn adapters() -> &'static [(&'static str, &'static str)] {
    static ALL: OnceLock<&'static [(&'static str, &'static str)]> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: Vec<(&'static str, &'static str)> = vec![("", "自动")];
        #[cfg(windows)]
        unsafe {
            use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1};
            if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
                for i in 0.. {
                    let Ok(adapter) = factory.EnumAdapters1(i) else { break };
                    let Ok(desc) = adapter.GetDesc1() else { continue };
                    if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 || (desc.DedicatedVideoMemory as u64) < (2 << 30) {
                        continue;
                    }
                    let len = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
                    let name = String::from_utf16_lossy(&desc.Description[..len]).trim().to_owned();
                    if all.iter().any(|(v, _)| *v == name) {
                        continue;
                    }
                    let gb = (desc.DedicatedVideoMemory as u64 + (512 << 20)) >> 30;
                    let shown = format!("{} {gb} GB", name.trim_start_matches("NVIDIA ").trim_start_matches("GeForce ").to_ascii_uppercase());
                    all.push((Box::leak(name.into_boxed_str()), Box::leak(shown.into_boxed_str())));
                }
            }
        }
        Box::leak(all.into_boxed_slice())
    })
}

const ON_UNSET: &[(&str, &str)] = &[("1", "开"), ("", "关")];
const UNSET_ON: &[(&str, &str)] = &[("", "关"), ("1", "开")];
const STAGES: &[(&str, &str)] = &[("2", "2"), ("1", "1"), ("0", "0 关")];
const ABOUT_SHADOW_LIFT: [&str; 3] = [
    "在界面之前提亮画面里偏暗的像素。",
    "0% 为关闭，100% 是最大灰度提升。",
    "即时生效并保存，无需重启。",
];

#[rustfmt::skip]
const ITEMS: &[Item] = &[
    Item { var: "VICTORY_ADVISOR", label: "性能瓶颈提示 (F2)", values: &[("0", "关"), ("1", "开")], live: true },
    Item { var: UPSCALE, label: "超分辨率 (AMD FSR 3)", values: &[("1", "开"), ("0", "关")], live: false },
    Item { var: FRAMEGEN, label: "帧生成 (AMD FSR 3)", values: &[("1", "开（固定 2 倍）"), ("0", "关")], live: false },
    Item { var: "VICTORY_MOVIE_GATE", label: "过场时暂停帧生成", values: UNSET_ON, live: false },
    Item { var: "VICTORY_MENU_FPS", label: "帧率上限", values: &[("1000", "不限"), ("120", "120"), ("60", "60"), ("30", "30（游戏默认）")], live: false },
    Item { var: "VICTORY_FPS_LINE", label: "顶部帧率显示", values: &[("1", "开"), ("0", "关")], live: true },
    Item { var: "VICTORY_PANEL", label: "数据面板 (F3)", values: &[("0", "关"), ("1", "开")], live: true },
    Item { var: "VICTORY_FULLSCREEN", label: "全屏（无边框）", values: UNSET_ON, live: false },
    Item { var: "VICTORY_CONTROLS", label: "操作方式", values: &[("", "自动"), ("keyboard", "键盘"), ("gamepad", "手柄"), ("dualsense", "DUALSENSE（原生）")], live: false },
    Item { var: "VICTORY_MOUSE_CAPTURE", label: "锁定鼠标", values: UNSET_ON, live: false },
    Item { var: "VICTORY_MNK", label: "鼠标键盘", values: UNSET_ON, live: false },
    Item { var: BINDS, label: "按键绑定", values: &[("", "回车打开")], live: false },
    Item { var: "VICTORY_VEHICLE_AUTO_CENTER", label: "载具镜头自动回正", values: UNSET_ON, live: true },
    Item { var: "VICTORY_IME_ENGLISH", label: "英文键盘布局", values: UNSET_ON, live: false },
    Item { var: ADAPTER, label: "GPU", values: &[("", "自动")], live: false },
    Item { var: "VICTORY_MENU_CONSOLE", label: "主机模式", values: &[("series-x", "SERIES X"), ("series-s", "SERIES S（更快）")], live: false },
    Item { var: X_RES, label: "SERIES X 画面", values: &[("1440", "2560X1440"), ("1080to1440", "1080P 升 1440P"), ("4k", "3840X2160")], live: false },
    Item { var: S_RES, label: "SERIES S 画面", values: &[("720", "1280X720（游戏默认）"), ("626", "1113X626（更快）")], live: false },
    Item { var: "VICTORY_AMBIENT", label: "环境光估计", values: &[("0.8", "0.8"), ("1", "1"), ("0.5", "0.5"), ("", "关")], live: false },
    Item { var: "VICTORY_SHADOW_LIFT", label: "阴影灰度提升", values: &[("0", "0%（关）"), ("0.03", "10%"), ("0.06", "20%"), ("0.09", "30%"), ("0.12", "40%"), ("0.15", "50%"), ("0.18", "60%"), ("0.21", "70%"), ("0.24", "80%"), ("0.27", "90%"), ("0.3", "100%（最高）")], live: true },
    Item { var: "VICTORY_PROBE_NEUTRAL", label: "中性探测光", values: &[("0.3", "开"), ("0", "关")], live: false },
    Item { var: "VICTORY_AMBIENT_SPECULAR", label: "反射估计", values: ON_UNSET, live: false },
    Item { var: "VICTORY_AMBIENT_AIR", label: "雾亮度上限", values: &[("1", "1"), ("1.5", "1.5"), ("2", "2"), ("", "不限")], live: false },
    Item { var: "VICTORY_BVH_BUILDER", label: "光线追踪", values: UNSET_ON, live: false },
    Item { var: "VICTORY_HW_RT", label: "硬件光线追踪", values: UNSET_ON, live: false },
    Item { var: "VICTORY_WATER_LIGHT", label: "水面光照", values: UNSET_ON, live: false },
    Item { var: "VICTORY_LEAVE_OUT", label: "面部变形与热浪", values: &[("02384a60fda6f2d0,731a39171b568298", "跳过"), ("", "执行（更慢、拖影）")], live: false },
    Item { var: "VICTORY_EARLY_DEPTH", label: "提前深度测试", values: ON_UNSET, live: false },
    Item { var: "VICTORY_WC_NO_BACK", label: "跳过大块回传", values: ON_UNSET, live: false },
    Item { var: "VICTORY_SOFT_VIEWS", label: "软视图（避免切换卡死）", values: &[("copies", "开"), ("", "关")], live: false },
    Item { var: "VICTORY_TEXTURE_NO_WAIT", label: "纹理不等待", values: ON_UNSET, live: false },
    Item { var: "VICTORY_PAINTED_EVERY", label: "重绘纹理检查", values: &[("", "关"), ("1", "每帧"), ("4", "每 4 帧")], live: false },
    Item { var: "VICTORY_RELAY", label: "中继（速度/三角形）", values: STAGES, live: false },
    Item { var: "VICTORY_CARD_STEPS", label: "显卡步骤", values: STAGES, live: false },
    Item { var: "VICTORY_PLACED_FILLS", label: "放置副本后的常量", values: UNSET_ON, live: false },
    Item { var: "VICTORY_NARROW_BARRIERS", label: "窄范围 GPU 屏障", values: UNSET_ON, live: false },
    Item { var: "VICTORY_INDIRECT_BATCH", label: "间接绘制批处理", values: STAGES, live: false },
    Item { var: "VICTORY_CARD_BUFFERS_MIN_KB", label: "显卡比对起点 (KB)", values: &[("64", "64"), ("1024", "1024")], live: false },
    Item { var: "VICTORY_PORT_CONSTANTS", label: "常量堆原位", values: UNSET_ON, live: false },
    Item { var: "VICTORY_THIN", label: "精简列表", values: ON_UNSET, live: false },
    Item { var: "VICTORY_JOIN_PARTS", label: "合并分段", values: &[("8", "8"), ("", "1（关）")], live: false },
    Item { var: "VICTORY_ASYNC_SUBMIT", label: "异步提交（无需精简列表也能帧生成）", values: UNSET_ON, live: false },
];

fn about_item(var: &str) -> [&'static str; 3] {
    match var {
        "VICTORY_ADVISOR" => [
            "屏幕顶部会有一行字，说明是什么在限制帧率",
            "（显卡、CPU，还是着色器仍在编译），并给出建议。",
            "游戏中按 F2 可随时开关。",
        ],
        UPSCALE => [
            "AMD FSR 3 超分辨率：游戏先渲染小尺寸画面，",
            "再放大到全屏。渲染尺寸由 SERIES X/S 画面决定。",
            "帧生成需要它；关闭则用游戏自带的放大。",
        ],
        FRAMEGEN => [
            "在游戏帧之间插入生成的帧（AMD FSR 3）：",
            "动作更顺滑，输入延迟略增。固定 2 倍（帧数翻倍）。",
            "需要先开启超分辨率，改动后重启生效。",
        ],
        "VICTORY_MOVIE_GATE" => [
            "开启：游戏播放过场影片时暂停帧生成。",
            "游戏世界里几乎每帧都在处理影片，",
            "开启后可能整段时间都不生成帧。",
        ],
        "VICTORY_MENU_FPS" => [
            "每秒最多显示的帧数。30 是主机上的帧率。",
            "限帧能让帧间隔更均匀、显卡更凉。",
            "NONE 表示不限，能跑多少跑多少。",
        ],
        "VICTORY_FPS_LINE" => [
            "屏幕顶部显示帧率与每帧耗时的这一行。",
            "",
            "",
        ],
        "VICTORY_PANEL" => [
            "一个数据面板：帧时间、显卡与内存占用、",
            "被跳过或正在等待的内容。游戏中按 F3 开关。",
            "",
        ],
        "VICTORY_FULLSCREEN" => [
            "开启：游戏以无边框窗口铺满屏幕。",
            "关闭：普通窗口，可移动、可缩放。",
            "",
        ],
        "VICTORY_CONTROLS" => [
            "AUTO：手柄提示；开启鼠标键盘时显示按键提示。",
            "GAMEPAD、DUALSENSE：只用手柄。",
            "KEYBOARD：游戏始终识别键盘和鼠标。",
        ],
        "VICTORY_MOUSE_CAPTURE" => [
            "开启：鼠标锁定在游戏窗口内，指针隐藏。",
            "关闭：指针保持自由。",
            "",
        ],
        "VICTORY_MNK" => [
            "开启：用键盘和鼠标游玩（按键见按键绑定），",
            "游戏会显示键盘提示。",
            "关闭：只用手柄，显示手柄提示。",
        ],
        BINDS => [
            "回车打开动作与按键列表，可为其改绑",
            "其他按键或鼠标键。需要先开启鼠标键盘。",
            "",
        ],
        "VICTORY_VEHICLE_AUTO_CENTER" => [
            "开启：驾驶载具时镜头自动回到车后。",
            "关闭：镜头停在你转到的方向。",
            "",
        ],
        "VICTORY_IME_ENGLISH" => [
            "开启：游戏窗口使用英文键盘布局，",
            "其他语言的输入法不会抢走按键。",
            "",
        ],
        ADAPTER => [
            "多显卡电脑上用哪块显卡跑游戏。",
            "AUTO 交给 Windows 和游戏自己选。",
            "",
        ],
        "VICTORY_MENU_CONSOLE" => [
            "游戏按哪台主机运行。SERIES X：画面更大、细节更多。",
            "SERIES S：细节更少、尺寸更小，",
            "在小显卡上更快。",
        ],
        X_RES => [
            "作为 SERIES X 时游戏的渲染尺寸，越小越快。",
            "1080P 升 1440P：按 1080P 渲染，以 1440P 显示。",
            "",
        ],
        S_RES => ABOUT_S_RES,
        "VICTORY_AMBIENT" => [
            "为游戏用光追照亮的地方补光，但不启用光追。",
            "数值越高，阴影处越亮。",
            "OFF：不补光，房间和阴影更暗。",
        ],
        "VICTORY_PROBE_NEUTRAL" => [
            "开启：环境光估计不覆盖处使用中性灰光，",
            "代替带色的偏色。光追开启或光估计关闭时无效。",
            "",
        ],
        "VICTORY_AMBIENT_SPECULAR" => [
            "开启：反射用替代内容代替天空，",
            "偶尔会偏色：反射看着不对就关闭。",
            "",
        ],
        "VICTORY_AMBIENT_AIR" => [
            "雾和霾可以达到的最大亮度，调低能避免过亮。",
            "NONE：按游戏原本的量。",
            "",
        ],
        "VICTORY_BVH_BUILDER" => [
            "游戏的光线追踪：光照、阴影、反射。",
            "最好看但更慢，也占更多显存。",
            "关闭：由环境光估计代替。",
        ],
        "VICTORY_HW_RT" => [
            "用显卡的光追核心执行游戏的光线。",
            "试验项：替代上面的光追，不能同时开。",
            "光追着色器会重新翻译。",
        ],
        "VICTORY_WATER_LIGHT" => [
            "开启：水面按自身深度取光。关闭：",
            "水更暗更蓝，速度略快。",
            "",
        ],
        "VICTORY_LEAVE_OUT" => [
            "跳过：略去游戏的两个步骤——面部变形和热浪，",
            "更快，但在某些显卡上会破坏",
            "画面。执行：两项都照常进行。",
        ],
        "VICTORY_EARLY_DEPTH" => [
            "开启：被遮挡的像素在着色前就丢弃，与主机一致。",
            "更快。关闭仅用于",
            "测试。",
        ],
        "VICTORY_WC_NO_BACK" => [
            "开启：着色器写入大缓冲的内容留在显卡上，",
            "不再每帧回传到 CPU。更快。",
            "只有排查画面缺失时才关闭。",
        ],
        "VICTORY_SOFT_VIEWS" => [
            "开启：游戏映射两次的内存以副本保存，",
            "不用窗口视图——那会在切换时卡死游戏。",
            "",
        ],
        "VICTORY_TEXTURE_NO_WAIT" => [
            "开启：仍在加载的纹理先显示已有内容，不等待。",
            "减少卡顿，但纹理会短暂",
            "模糊。",
        ],
        "VICTORY_PAINTED_EVERY" => [
            "游戏未声明就重绘的纹理会按此频率检查。",
            "越频繁越早看到变化，但更耗时。",
            "OFF：按常规检查。",
        ],
        "VICTORY_RELAY" => [
            "由我们的线程把游戏的绘制提交给显卡。",
            "级别越高越快，某些电脑上可能出现",
            "破损三角形：出现就调低。",
        ],
        "VICTORY_CARD_STEPS" => [
            "原来在 CPU 上等显卡的步骤改由显卡按序完成。",
            "级别越高越快：",
            "画面异常就调低。",
        ],
        "VICTORY_PLACED_FILLS" => [
            "开启：读取刚写入内容的填充直接从显卡取数，",
            "不必先等待。某些电脑上更快。",
            "",
        ],
        "VICTORY_NARROW_BARRIERS" => [
            "开启：GPU 任务间的等待只覆盖真正用到的部分，",
            "而不是全部。可能更快。属试验项：",
            "画面异常就关闭。",
        ],
        "VICTORY_INDIRECT_BATCH" => [
            "由显卡自己算出参数的绘制改为批量提交。",
            "级别越高批量越大、更快。",
            "画面部分缺失就调低。",
        ],
        "VICTORY_CARD_BUFFERS_MIN_KB" => [
            "在显卡上（而非 CPU）检查变化的最小缓冲尺寸。",
            "64 会让更多缓冲在显卡上检查：",
            "省 CPU 时间，多占显存。",
        ],
        "VICTORY_PORT_CONSTANTS" => [
            "开启：游戏的小型图形常量堆直接常驻显存，",
            "不再做副本。属试验项：",
            "画面异常就关闭。",
        ],
        "VICTORY_THIN" => [
            "开启：游戏的绘制调用记录在我们的线程上。",
            "通常更快。帧生成需要它，或者需要",
            "异步提交。",
        ],
        "VICTORY_JOIN_PARTS" => [
            "游戏工作分成多少段一起提交给显卡。",
            "8 表示更少、更大的块：省 CPU 时间。",
            "",
        ],
        "VICTORY_ASYNC_SUBMIT" => [
            "开启：提交给显卡的工作由我们的线程按序发出。",
            "让帧生成在精简列表关闭时也能运行。",
            "",
        ],
        "VICTORY_SHADOW_LIFT" => ABOUT_SHADOW_LIFT,
        _ => [""; 3],
    }
}

const ABOUT_SAVE_RESTART: [&str; 3] = [
    "保存这些设置并重启游戏，使其生效。",
    "上次游戏存档之后的进度会丢失。",
    "",
];
const ABOUT_SAVE_NEXT: [&str; 3] = [
    "把这些设置留到下次启动。每处改动",
    "也会即时保存，这里只是再确认一次。",
    "",
];
const ABOUT_RESET: [&str; 3] = [
    "删除已保存的设置：",
    "下次启动恢复启动器默认值。游戏存档会保留。",
    "",
];
const ABOUT_CLOSE: [&str; 3] = [
    "关闭此菜单。改动在你操作时就已保存。",
    "",
    "",
];

const ABOUT_SAVE_QUIT: [&str; 3] = [
    "保存这些设置并退出游戏。",
    "上次游戏存档之后的进度会丢失。",
    "",
];

const ACTIONS: [&str; 9] = [
    "预载着色器（重启游戏）",
    "清除着色器缓存（重启游戏）",
    "全部恢复默认",
    "导出存档（到游戏文件夹 SAVES）",
    "导入存档（从 SAVES 选择）",
    "关闭",
    "保存并退出游戏",
    "保存并立即重启",
    "保存到下次启动",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Then {
    Play,
    Preload,
    ClearShaders,
}

impl Then {
    fn switch(self) -> &'static str {
        match self {
            Then::Play => "",
            Then::Preload => "$env:VICTORY_PRELOAD='1'; ",
            Then::ClearShaders => "$env:VICTORY_CLEAR_SHADERS='1'; ",
        }
    }
}

fn get(var: &str) -> String {
    std::env::var(var).unwrap_or_default()
}

fn settings_file() -> Option<std::path::PathBuf> {
    let set = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    set("VICTORY_MENU_FILE")
        .or_else(|| set("VICTORY_HOME").map(|home| home.join("victory-settings.txt")))
        .or_else(|| set("LOCALAPPDATA").map(|base| base.join("victory").join("victory-settings.txt")))
}

pub(crate) fn warmup_seconds() -> Option<u64> {
    get("VICTORY_WARMUP_RESTART").parse().ok().filter(|s| *s > 0)
}

fn mark_written(mark: &std::path::Path) -> bool {
    if let Some(dir) = mark.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(mark, "this victory.exe was warmed up (its first start, then a restart)\r\n").is_ok()
}

pub(crate) fn warmup_notice(seconds: u64) -> Vec<String> {
    vec![
        "本版本首次启动：一次性预热".to_owned(),
        format!("进入游戏 {seconds} 秒后，游戏会自动重启"),
        "（标题画面按 A 即可进入）".to_owned(),
        "每个新版本只发生一次，且有必要：".to_owned(),
        "否则首次运行只有约 14 帧".to_owned(),
        String::new(),
    ]
}

fn new_console(command_line: &str, cwd: Option<&std::ffi::OsStr>) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{CREATE_NEW_CONSOLE, CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW};
    let mut line: Vec<u16> = command_line.encode_utf16().chain(Some(0)).collect();
    let cwd = cwd.map(|p| p.encode_wide().chain(Some(0)).collect::<Vec<_>>());
    let mut startup: STARTUPINFOW = unsafe { std::mem::zeroed() };
    startup.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
    let mut process: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    let made = unsafe {
        CreateProcessW(
            std::ptr::null(),
            line.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            CREATE_NEW_CONSOLE,
            std::ptr::null(),
            cwd.as_ref().map_or(std::ptr::null(), |p| p.as_ptr()),
            &startup,
            &mut process,
        )
    };
    if made == 0 {
        return Err(std::io::Error::last_os_error());
    }
    unsafe {
        CloseHandle(process.hThread);
        CloseHandle(process.hProcess);
    }
    Ok(())
}

fn live(item: &Item) -> bool {
    item.live || (item.var == "VICTORY_MENU_FRAMEGEN" && crate::streamline::framegen_live())
}

fn fps_line_on() -> &'static AtomicBool {
    static ON: OnceLock<AtomicBool> = OnceLock::new();
    ON.get_or_init(|| AtomicBool::new(std::env::var_os("VICTORY_FPS_LINE").is_none_or(|v| v != "0")))
}

/// F3 面板关闭时顺带把顶部帧率行一起关掉：两者是一体，收面板不留小窗。
pub(super) fn fps_line_off() {
    if fps_line_on().swap(false, Ordering::Relaxed) {
        tracing::info!("F3 panel closed: the top fps line goes with it");
    }
}

fn fps_line() -> Option<String> {
    if !fps_line_on().load(Ordering::Relaxed) {
        return None;
    }
    if super::panel::shown().load(Ordering::Relaxed) {
        return None;
    }
    let fps = f64::from(super::METER_FPS_TENTHS.load(Ordering::Relaxed)) / 10.0;
    if fps <= 0.0 {
        return None;
    }
    Some(match crate::streamline::shown_per_frame() {
        1 => format!("帧率: {fps:.1}"),
        per => format!("帧率: 渲染 {fps:.1} / 帧生成后 {:.1}", fps * f64::from(per)),
    })
}

fn index_of(item: &Item, value: &str) -> Option<usize> {
    if item.var == "VICTORY_SHADOW_LIFT" && value.is_empty() {
        return Some(0);
    }
    item.values().iter().position(|(v, _)| *v == value)
}

fn shown_value(item: &Item, value: &str) -> String {
    match index_of(item, value) {
        Some(i) => item.values()[i].1.to_owned(),
        None if value.is_empty() => "未设置".to_owned(),
        None => value.to_ascii_uppercase(),
    }
}

#[derive(Clone, Copy)]
enum MenuKey {
    Keyboard(u16),
    Pad(u16),
}

static MENU_KEYS: Mutex<Vec<MenuKey>> = Mutex::new(Vec::new());
static PAD_TOGGLES: AtomicUsize = AtomicUsize::new(0);
static PAD_GENERATION: AtomicUsize = AtomicUsize::new(0);

pub fn settings_pad_capture() -> (bool, bool) {
    let pending = PAD_TOGGLES.load(Ordering::Acquire) != 0;
    (crate::SETTINGS_MENU_OPEN.load(Ordering::Relaxed), pending)
}

pub fn settings_pad_key(key: Option<u16>) {
    let mut keys = MENU_KEYS.lock().unwrap_or_else(|e| e.into_inner());
    match key {
        Some(vk) => {
            if vk == VK_F1 {
                PAD_TOGGLES.fetch_add(1, Ordering::Relaxed);
            }
            keys.push(MenuKey::Pad(vk));
        }
        None => {
            PAD_GENERATION.fetch_add(1, Ordering::Release);
            keys.retain(|key| {
                if matches!(key, MenuKey::Pad(VK_F1)) {
                    PAD_TOGGLES.fetch_sub(1, Ordering::Release);
                }
                matches!(key, MenuKey::Keyboard(_))
            });
        }
    }
}

fn focused() -> bool {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
    process == std::process::id()
}

fn watch_keys() {
    static WATCH: std::sync::Once = std::sync::Once::new();
    WATCH.call_once(|| {
        let _ = std::thread::Builder::new().name("settings menu keys".into()).spawn(|| {
            const WATCHED: [u16; 7] = [VK_F1, VK_UP, VK_DOWN, VK_LEFT, VK_RIGHT, VK_RETURN, VK_ESCAPE];
            const REPEAT_DELAY: u32 = 30;
            const REPEAT_EVERY: u32 = 6;
            let mut held = [0u32; WATCHED.len()];
            loop {
                std::thread::sleep(Duration::from_millis(10));
                let ours = focused();
                for (i, &vk) in WATCHED.iter().enumerate() {
                    let down = ours && unsafe { GetAsyncKeyState(i32::from(vk)) } < 0;
                    if down {
                        let repeatable = matches!(vk, VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT);
                        let fire = held[i] == 0
                            || (repeatable
                                && held[i] >= REPEAT_DELAY
                                && (held[i] - REPEAT_DELAY) % REPEAT_EVERY == 0);
                        if fire {
                            MENU_KEYS.lock().unwrap_or_else(|e| e.into_inner()).push(MenuKey::Keyboard(vk));
                        }
                        held[i] = held[i].saturating_add(1);
                    } else {
                        held[i] = 0;
                    }
                }
            }
        });
    });
}

fn scale_pct(height: u32) -> u32 {
    std::env::var("VICTORY_UI_PCT").ok().and_then(|v| v.parse::<u32>().ok()).filter(|&s| s >= 50).unwrap_or_else(|| ((height * 117) / 1080).clamp(95, 275))
}

#[inline]
fn s(base: u32, pct: u32) -> u32 {
    ((base * pct) + 50) / 100
}

fn menu_size(pct: u32) -> (u32, u32) {
    (s(676, pct).max(490), s(592, pct).max(416))
}

fn pill_size(pct: u32) -> (u32, u32) {
    (s(220, pct).max(160), s(30, pct).max(24))
}

struct Buffers {
    format: DXGI_FORMAT,
    pct: u32,
    width: u32,
    height: u32,
    pitch: u32,
    uploads: Vec<(ID3D12Resource, *mut u8)>,
    card: ID3D12Resource,
    turn: usize,
    fresh: bool,
    used: bool,
}

unsafe impl Send for Buffers {}

impl Buffers {
    fn new(host: &Host, format: DXGI_FORMAT, pct: u32) -> Option<Buffers> {
        let (width, height) = menu_size(pct);
        let pitch = (width * bpp(format)?).next_multiple_of(256);
        let bytes = u64::from(pitch) * u64::from(height);
        let uploads = (0..UPLOADS).map(|_| host.upload_buffer(bytes)).collect::<Option<Vec<_>>>()?;
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: bytes,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut card: Option<ID3D12Resource> = None;
        unsafe {
            host.device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut card)
                .ok()?;
        }
        Some(Buffers { format, pct, width, height, pitch, uploads, card: card?, turn: 0, fresh: false, used: false })
    }

    fn upload(&mut self, picture: Vec<u8>) {
        self.turn = (self.turn + 1) % UPLOADS;
        unsafe { std::ptr::copy_nonoverlapping(picture.as_ptr(), self.uploads[self.turn].1, picture.len()) };
        self.fresh = true;
    }
}

pub(super) struct Menu {
    values: Vec<String>,
    started: Vec<String>,
    at: usize,
    note: String,
    changed: bool,
    painted: Option<String>,
    buffers: Option<Buffers>,
    failed: bool,
    imports: Vec<String>,
    import_at: usize,
    picking: bool,
    binds: Option<binds::Binds>,
}

impl Menu {
    pub(super) fn new() -> Menu {
        watch_keys();
        if std::env::var_os("VICTORY_MENU_OPEN").is_some_and(|v| v == "1") {
            crate::SETTINGS_MENU_OPEN.store(true, Ordering::Relaxed);
        }
        let values: Vec<String> = ITEMS
            .iter()
            .map(|i| {
                let v = get(i.var);
                match i.var {
                    // 旧的 2-6 倍帧生成设置一律当作「开」（FSR 3 帧生成固定 2 倍）。
                    FRAMEGEN => match v.as_str() {
                        "2" | "3" | "4" | "5" | "6" => "1".to_owned(),
                        _ => v,
                    },
                    // 超分辨率从未设置过时默认开：它是这套配置的基础。
                    UPSCALE if v.is_empty() => "1".to_owned(),
                    _ if i.var == "VICTORY_VEHICLE_AUTO_CENTER" && v != "1" => String::new(),
                    _ => v,
                }
            })
            .collect();
        Menu {
            started: values.clone(),
            values,
            at: 0,
            note: String::new(),
            changed: true,
            painted: None,
            buffers: None,
            failed: false,
            imports: Vec::new(),
            import_at: 0,
            picking: false,
            binds: None,
        }
    }

    fn open() -> bool {
        crate::SETTINGS_MENU_OPEN.load(Ordering::Relaxed)
    }

    fn value(&self, var: &str) -> &str {
        ITEMS.iter().position(|i| i.var == var).map_or("", |i| self.values[i].as_str())
    }

    fn hidden(&self, row: usize) -> bool {
        let series_s = self.value(CONSOLE) == "series-s";
        ITEMS.get(row).is_some_and(|i| if series_s { i.var == X_RES } else { i.var == S_RES })
    }

    fn rows(&self) -> Vec<usize> {
        (0..ITEMS.len() + ACTIONS.len()).filter(|r| !self.hidden(*r)).collect()
    }

    fn step(&self, step: isize) -> usize {
        let rows = self.rows();
        let n = rows.len() as isize;
        match rows.iter().position(|r| *r == self.at) {
            Some(p) => rows[(p as isize + step).rem_euclid(n) as usize],
            None => rows.iter().copied().find(|r| *r > self.at).unwrap_or(rows[0]),
        }
    }

    fn render_menu(&self, width: u32, height: u32, pct: u32, format: DXGI_FORMAT, pitch: usize) -> Option<Vec<u8>> {
        let mut c = Canvas::new(width, height)?;
        let border = (pct / 100).max(1);
        let bar_h = s(3, pct).max(2);
        let pad_x = s(16, pct) as i32;
        let shadow = (pct / 110).max(1) as i32;

        c.clear(theme::BG);
        c.stroke_border(border, theme::BORDER);
        c.top_gradient_bar(bar_h, theme::PINK, theme::CYAN);

        let hdr_y = (bar_h + s(10, pct)) as i32;
        let div1_y = bar_h + s(51, pct);
        let row_h = s(21, pct) as i32;
        let f_row = s(13, pct) as i32;
        let f_tag = s(11, pct) as i32;
        let footer_y = height.saturating_sub(s(94, pct));
        let f_foot = s(11, pct) as i32;

        // 1. IMPORT SAVE picker view
        if self.picking {
            let (right_hint, help) = if crate::settings_pad_mode() != crate::SettingsPadMode::Off {
                ("ESC / B：返回", "上下选择   连按两次回车或 A 导入")
            } else {
                ("ESC：返回", PICK_HELP)
            };
            c.text(pad_x, hdr_y, PICK_TITLE, "Segoe UI", s(17, pct) as i32, true, theme::TEXT, shadow);
            c.text_right(width as i32 - pad_x, hdr_y + s(3, pct) as i32, right_hint, "Consolas", s(12, pct) as i32, false, theme::MUTED, shadow);
            c.text(pad_x, hdr_y + s(23, pct) as i32, help, "Consolas", s(11, pct) as i32, false, theme::MUTED, shadow);
            c.fill_rect(pad_x as u32, div1_y, width.saturating_sub(pad_x as u32), div1_y + border, theme::DIVIDER);

            let mut y = (div1_y + s(8, pct)) as i32;
            let mut avail = ROWS;
            if self.imports.is_empty() {
                c.text(s(22, pct) as i32, y, PICK_NONE, "Consolas", f_row, false, theme::AMBER, shadow);
                y += row_h;
                avail = ROWS.saturating_sub(1);
            }
            let total = self.imports.len() + 1;
            let first = self.import_at.saturating_sub(avail / 2).min(total.saturating_sub(avail));
            for row in first..(first + avail).min(total) {
                let selected = row == self.import_at;
                if selected {
                    let ry0 = (y - s(2, pct) as i32).max(0) as u32;
                    let ry1 = (y + row_h - s(3, pct) as i32).max(0) as u32;
                    c.fill_rect(s(10, pct), ry0, width.saturating_sub(s(10, pct)), ry1, theme::ROW_HI);
                    c.fill_rect(s(10, pct), ry0, s(13, pct), ry1, theme::PINK);
                }
                let (name, col) = match self.imports.get(row) {
                    Some(n) => (shown_name(n), if selected { theme::CYAN } else { theme::TEXT }),
                    None => (PICK_BACK.to_owned(), theme::PINK),
                };
                c.text(s(22, pct) as i32, y, &name, "Consolas", f_row, selected, col, shadow);
                y += row_h;
            }

            c.fill_rect(pad_x as u32, footer_y, width.saturating_sub(pad_x as u32), footer_y + border, theme::DIVIDER);
            let mut fy = (footer_y + s(7, pct)) as i32;
            for line in ABOUT_PICK {
                c.text(pad_x, fy, line, "Consolas", f_foot, false, theme::CYAN, shadow);
                fy += s(14, pct) as i32;
            }
            let note_txt = if self.note.is_empty() {
                format!("SAVES 中共 {} 个", self.imports.len())
            } else {
                self.note.clone()
            };
            c.text(pad_x, fy, &note_txt, "Consolas", f_foot, false, theme::AMBER, shadow);
            c.text(pad_x, fy + s(16, pct) as i32, REPO, "Consolas", f_foot, false, theme::MUTED, shadow);
            return c.pack(format, pitch);
        }

        // 2. KEY BINDINGS sub-menu view
        if let Some(b) = &self.binds {
            c.text(pad_x, hdr_y, BINDS_TITLE, "Segoe UI", s(17, pct) as i32, true, theme::TEXT, shadow);
            c.text_right(width as i32 - pad_x, hdr_y + s(3, pct) as i32, "ESC：返回", "Consolas", s(12, pct) as i32, false, theme::MUTED, shadow);
            c.text(pad_x, hdr_y + s(23, pct) as i32, BINDS_HELP, "Consolas", s(11, pct) as i32, false, theme::MUTED, shadow);
            c.fill_rect(pad_x as u32, div1_y, width.saturating_sub(pad_x as u32), div1_y + border, theme::DIVIDER);

            let val_x = s(366, pct) as i32;
            let mut y = (div1_y + s(8, pct)) as i32;
            let total = binds::ROWS.len() + 1;
            let first = b.at.saturating_sub(ROWS / 2).min(total.saturating_sub(ROWS));
            for row in first..(first + ROWS).min(total) {
                let selected = row == b.at;
                if selected {
                    let ry0 = (y - s(2, pct) as i32).max(0) as u32;
                    let ry1 = (y + row_h - s(3, pct) as i32).max(0) as u32;
                    c.fill_rect(s(10, pct), ry0, width.saturating_sub(s(10, pct)), ry1, theme::ROW_HI);
                    c.fill_rect(s(10, pct), ry0, s(13, pct), ry1, theme::PINK);
                }
                match binds::ROWS.get(row) {
                    Some((name, label)) => {
                        let value = b.value(name);
                        let shown = if value.is_empty() { "未绑定" } else { &value };
                        let lbl_col = if selected { theme::TEXT } else { theme::LABEL };
                        let val_col = if shown == "未绑定" { theme::MUTED } else { theme::CYAN };
                        c.text(s(22, pct) as i32, y, label, "Consolas", f_row, selected, lbl_col, shadow);
                        c.text(val_x, y, shown, "Consolas", f_row, selected, val_col, shadow);
                    }
                    None => {
                        c.text(s(22, pct) as i32, y, BINDS_BACK, "Consolas", f_row, true, theme::PINK, shadow);
                    }
                }
                y += row_h;
            }

            c.fill_rect(pad_x as u32, footer_y, width.saturating_sub(pad_x as u32), footer_y + border, theme::DIVIDER);
            let mut fy = (footer_y + s(7, pct)) as i32;
            for line in ABOUT_BINDS {
                c.text(pad_x, fy, line, "Consolas", f_foot, false, theme::CYAN, shadow);
                fy += s(14, pct) as i32;
            }
            let note_txt = if self.note.is_empty() {
                "已立即保存到 BINDINGS.INI"
            } else {
                &self.note
            };
            c.text(pad_x, fy, note_txt, "Consolas", f_foot, false, theme::AMBER, shadow);
            c.text(pad_x, fy + s(16, pct) as i32, REPO, "Consolas", f_foot, false, theme::MUTED, shadow);
            return c.pack(format, pitch);
        }

        // 3. Normal settings menu
        let (close_hint, help) = match crate::settings_pad_mode() {
            crate::SettingsPadMode::StickShortcut => ("F1 / ESC / L3+R3 / B", "方向键选择或修改   A/回车 应用"),
            crate::SettingsPadMode::MenuOnly => ("F1 / ESC / B：关闭", "方向键选择或修改   A/回车 应用"),
            crate::SettingsPadMode::Off => ("F1 / ESC：关闭", "上下选择   左右修改（自动保存）   回车应用"),
        };
        c.text(pad_x, hdr_y, "Stellasea33-amd-victory 设置", "Segoe UI", s(17, pct) as i32, true, theme::TEXT, shadow);
        c.text_right(width as i32 - pad_x, hdr_y + s(3, pct) as i32, close_hint, "Consolas", s(12, pct) as i32, false, theme::MUTED, shadow);
        c.text(pad_x, hdr_y + s(23, pct) as i32, help, "Consolas", s(11, pct) as i32, false, theme::MUTED, shadow);
        c.fill_rect(pad_x as u32, div1_y, width.saturating_sub(pad_x as u32), div1_y + border, theme::DIVIDER);

        let rows = self.rows();
        let total = rows.len();
        let at = rows.iter().position(|r| *r == self.at).unwrap_or(0);
        let first = at.saturating_sub(ROWS / 2).min(total.saturating_sub(ROWS));
        let val_x = s(366, pct) as i32;
        let mut y = (div1_y + s(8, pct)) as i32;

        for &row in &rows[first..(first + ROWS).min(total)] {
            let selected = row == self.at;
            if selected {
                let ry0 = (y - s(2, pct) as i32).max(0) as u32;
                let ry1 = (y + row_h - s(3, pct) as i32).max(0) as u32;
                c.fill_rect(s(10, pct), ry0, width.saturating_sub(s(10, pct)), ry1, theme::ROW_HI);
                c.fill_rect(s(10, pct), ry0, s(13, pct), ry1, theme::PINK);
            }
            if let Some(item) = ITEMS.get(row) {
                let value = &self.values[row];
                let shown = shown_value(item, value);
                let is_changed = *value != self.started[row];
                let is_live = live(item);
                let lbl_col = if selected { theme::TEXT } else { theme::LABEL };
                c.text(s(22, pct) as i32, y, item.label, "Consolas", f_row, selected, lbl_col, shadow);

                let val_col = match shown.as_str() {
                    "开" | "开（固定 2 倍）" => theme::MINT,
                    "关" | "0%（关）" | "未设置" => theme::MUTED,
                    "质量" | "平衡" | "性能" | "超高性能"
                    | "3840X2160" | "2560X1440" | "1280X720（游戏默认）"
                    | "1113X626（更快）" | "回车打开" => theme::CYAN,
                    _ => theme::TEXT,
                };
                let val_txt = format!("< {shown} >");
                c.text(val_x, y, &val_txt, "Consolas", f_row, selected, val_col, shadow);

                let tag = if is_changed {
                    if is_live { "*即时" } else { "*" }
                } else if is_live {
                    "即时"
                } else {
                    ""
                };
                if !tag.is_empty() {
                    let tag_col = if is_changed { theme::AMBER } else { theme::MINT };
                    c.text_right(width as i32 - pad_x, y + s(2, pct) as i32, tag, "Consolas", f_tag, true, tag_col, shadow);
                }
            } else {
                let act_idx = row - ITEMS.len();
                let act_col = if act_idx == SAVE_RESTART || act_idx == SAVE_QUIT {
                    theme::PINK
                } else if act_idx == SAVE_NEXT || act_idx == EXPORT || act_idx == IMPORT {
                    theme::CYAN
                } else if act_idx == CLEAR || act_idx == RESET {
                    theme::AMBER
                } else if selected {
                    theme::TEXT
                } else {
                    theme::LABEL
                };
                c.text(s(22, pct) as i32, y, ACTIONS[act_idx], "Consolas", f_row, true, act_col, shadow);
            }
            y += row_h;
        }

        // Per-item description + Footer
        c.fill_rect(pad_x as u32, footer_y, width.saturating_sub(pad_x as u32), footer_y + border, theme::DIVIDER);
        let mut fy = (footer_y + s(7, pct)) as i32;
        let (about, about_col): ([&str; 3], _) = if self.at == ITEMS.len() + PRELOAD {
            (ABOUT_PRELOAD, theme::CYAN)
        } else if self.at == ITEMS.len() + CLEAR {
            (ABOUT_CLEAR, theme::AMBER)
        } else if self.at == ITEMS.len() + EXPORT {
            (ABOUT_EXPORT, theme::CYAN)
        } else if self.at == ITEMS.len() + IMPORT {
            (ABOUT_IMPORT, theme::CYAN)
        } else if ITEMS.get(self.at).is_some_and(|i| i.var == S_RES) {
            (ABOUT_S_RES, theme::CYAN)
        } else if ITEMS.get(self.at).is_some_and(|i| i.var == "VICTORY_SHADOW_LIFT") {
            (ABOUT_SHADOW_LIFT, theme::CYAN)
        } else if ITEMS.get(self.at).is_some_and(|i| i.var == FRAMEGEN && !live(i))
            && !matches!(self.values[self.at].as_str(), "" | "0")
        {
            (ABOUT_FRAMEGEN_RESTART, theme::AMBER)
        } else if self.at == ITEMS.len() + SAVE_RESTART {
            (ABOUT_SAVE_RESTART, theme::PINK)
        } else if self.at == ITEMS.len() + SAVE_NEXT {
            (ABOUT_SAVE_NEXT, theme::CYAN)
        } else if self.at == ITEMS.len() + SAVE_QUIT {
            (ABOUT_SAVE_QUIT, theme::PINK)
        } else if self.at == ITEMS.len() + RESET {
            (ABOUT_RESET, theme::AMBER)
        } else if self.at == ITEMS.len() + CLOSE {
            (ABOUT_CLOSE, theme::MUTED)
        } else {
            (ITEMS.get(self.at).map_or([""; 3], |i| about_item(i.var)), theme::CYAN)
        };
        for line in about {
            if !line.is_empty() {
                c.text(pad_x, fy, line, "Consolas", f_foot, false, about_col, shadow);
            }
            fy += s(14, pct) as i32;
        }
        let note_txt = if self.note.is_empty() {
            "* = 已改动（自动保存；非即时项下次启动生效）"
        } else {
            &self.note
        };
        c.text(pad_x, fy, note_txt, "Consolas", f_foot, false, theme::AMBER, shadow);
        c.text(pad_x, fy + s(16, pct) as i32, REPO, "Consolas", f_foot, false, theme::MUTED, shadow);

        c.pack(format, pitch)
    }

    fn render_pill(line: &str, buf_w: u32, buf_h: u32, pct: u32, format: DXGI_FORMAT, pitch: usize) -> Option<Vec<u8>> {
        let (pw, ph) = pill_size(pct);
        let mut c = Canvas::new(buf_w, buf_h)?;
        let border = (pct / 100).max(1);
        let bar_h = s(2, pct).max(2);
        let shadow = (pct / 110).max(1) as i32;

        c.clear(theme::BG);
        c.fill_rect(0, 0, pw, ph, theme::BG);
        c.fill_rect(0, 0, pw, border, theme::BORDER);
        c.fill_rect(0, ph.saturating_sub(border), pw, ph, theme::BORDER);
        c.fill_rect(0, 0, border, ph, theme::BORDER);
        c.fill_rect(pw.saturating_sub(border), 0, pw, ph, theme::BORDER);
        let span = pw.saturating_sub(1).max(1) as f32;
        for x in 0..pw {
            let t = x as f32 / span;
            let r = (f32::from(theme::PINK.0) + (f32::from(theme::CYAN.0) - f32::from(theme::PINK.0)) * t).round() as u8;
            let g = (f32::from(theme::PINK.1) + (f32::from(theme::CYAN.1) - f32::from(theme::PINK.1)) * t).round() as u8;
            let b = (f32::from(theme::PINK.2) + (f32::from(theme::CYAN.2) - f32::from(theme::PINK.2)) * t).round() as u8;
            c.fill_rect(x, 0, x + 1, bar_h, (r, g, b));
        }
        c.text(s(10, pct) as i32, (bar_h + s(5, pct)) as i32, line, "Consolas", s(14, pct) as i32, true, theme::CYAN, shadow);
        c.pack(format, pitch)
    }

    fn hear_binding(&mut self) {
        let Some(b) = self.binds.as_mut() else { return };
        let Some(vk) = b.heard() else { return };
        let (name, label) = binds::ROWS[b.at];
        let key = binds::name(vk);
        self.note = if b.set(name, &key) {
            format!("{label}：{}", key.to_ascii_uppercase())
        } else {
            "无法写入 BINDINGS.INI".to_owned()
        };
        self.note = self.note.chars().take(COLUMNS as usize).collect();
        self.changed = true;
    }

    fn change(&mut self, i: usize, step: isize) {
        let item = &ITEMS[i];
        let n = item.values().len() as isize;
        let now = index_of(item, &self.values[i]).map_or(-1, |x| x as isize);
        let next = if now < 0 { if step > 0 { 0 } else { n - 1 } } else { (now + step).rem_euclid(n) };
        self.values[i] = item.values()[next as usize].0.to_owned();
        if live(item) {
            self.apply_live(i);
        }
        self.note.clear();
        if item.var == FRAMEGEN && !live(item) && !matches!(self.values[i].as_str(), "" | "0") {
            "开启帧生成需要重启".clone_into(&mut self.note);
        }
        self.match_series_s();
    }

    /// The Series S picture size stands on its own now that the upscaling is
    /// AMD's: nothing to match it to.
    fn match_series_s(&mut self) {}

    fn apply_live(&self, i: usize) {
        let (var, value) = (ITEMS[i].var, &self.values[i]);
        unsafe {
            if value.is_empty() {
                std::env::remove_var(var);
            } else {
                std::env::set_var(var, value);
            }
        }
        match var {
            "VICTORY_MENU_FRAMEGEN" => crate::streamline::set_framegen(value.parse().unwrap_or(0)),
            "VICTORY_FPS_LINE" => fps_line_on().store(value != "0", Ordering::Relaxed),
            "VICTORY_PANEL" => {
                let on = value == "1";
                super::panel::shown().store(on, Ordering::Relaxed);
                if !on {
                    fps_line_off();
                }
            }
            "VICTORY_ADVISOR" => super::panel::advisor_shown().store(value == "1", Ordering::Relaxed),
            _ => {}
        }
    }

    fn save(&mut self) -> bool {
        let Some(path) = settings_file() else {
            self.note = "找不到设置文件的位置".to_owned();
            return false;
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut kept: Vec<(String, String)> = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned())))
            .filter(|(k, _)| k.starts_with("VICTORY_"))
            .collect();
        for (i, item) in ITEMS.iter().enumerate() {
            if self.values[i] == self.started[i] {
                continue;
            }
            kept.retain(|(k, _)| k != item.var);
            kept.push((item.var.to_owned(), self.values[i].clone()));
        }
        let mut text = String::from("# 由 F1 菜单保存；每次启动时覆盖游戏设置（空值表示取消该项）。\r\n");
        for (k, v) in &kept {
            text.push_str(&format!("{k}={v}\r\n"));
        }
        match std::fs::write(&path, text) {
            Ok(()) => {
                tracing::info!(path = %path.display(), "settings menu: saved");
                self.started = self.values.clone();
                self.note = if std::env::var_os("VICTORY_MENU_FILE").is_some() {
                    "已保存，下次启动生效"
                } else {
                    "已保存，VICTORY.EXE 启动游戏时生效"
                }
                .to_owned();
                true
            }
            Err(e) => {
                tracing::warn!(error = %e, "settings menu: not saved");
                self.note = "无法保存设置文件".to_owned();
                false
            }
        }
    }

    fn restart(&mut self, then: Then) {
        self.restart_as(then, false);
    }

    fn restart_as(&mut self, then: Then, own_command: bool) {
        let quoted = |s: &std::ffi::OsStr| format!("'{}'", s.to_string_lossy().replace('\'', "''"));
        let (play, args) = match std::env::var_os("VICTORY_MENU_PLAY") {
            Some(_) => ("$env:VICTORY_MENU_PLAY".to_owned(), get("VICTORY_MENU_ARGS")),
            None => {
                let Some(exe) = std::env::current_exe().ok().filter(|_| own_command) else {
                    self.note = "已保存，请自行重新启动启动器".to_owned();
                    return;
                };
                let args: Vec<String> = std::env::args_os().skip(1).map(|a| quoted(&a)).collect();
                (quoted(exe.as_os_str()), args.join(" "))
            }
        };
        let cwd = std::env::var_os("VICTORY_MENU_CWD").filter(|p| !p.is_empty());
        let command = format!(
            "Start-Sleep 3; {}& {play} {args}; if ($LASTEXITCODE) {{ Read-Host '启动失败（见上方）。按回车关闭此窗口' }}",
            then.switch()
        );
        let shell = format!(
            "powershell.exe -NoProfile -ExecutionPolicy Bypass -Command \"{}\"",
            command.replace('"', "\\\"")
        );
        match new_console(&shell, cwd.as_deref()) {
            Ok(()) => {
                tracing::info!(command, ?then, "settings menu: restarting");
                unsafe {
                    use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
                    TerminateProcess(GetCurrentProcess(), 0);
                }
                std::process::exit(0);
            }
            Err(e) => {
                tracing::warn!(error = %e, "settings menu: restart failed");
                self.note = "已保存，但重启失败".to_owned();
            }
        }
    }

    fn warmup(&mut self) {
        static BEGAN: OnceLock<std::time::Instant> = OnceLock::new();
        static DONE: AtomicBool = AtomicBool::new(false);
        static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let Some(seconds) = warmup_seconds() else { return };
        if DONE.load(Ordering::Relaxed) {
            return;
        }
        let ever = crate::list::draws_ever();
        let this_frame = ever.saturating_sub(LAST.swap(ever, Ordering::Relaxed));
        if BEGAN.get().is_none() && this_frame < SCENE_DRAWS {
            return;
        }
        if BEGAN.get_or_init(std::time::Instant::now).elapsed() < Duration::from_secs(seconds) {
            return;
        }
        DONE.store(true, Ordering::Relaxed);
        let mark = std::path::PathBuf::from(get("VICTORY_WARMUP_MARK"));
        let marked = mark.as_os_str().is_empty() || mark_written(&mark);
        if marked {
            tracing::info!(seconds, mark = %mark.display(), "first start of this victory.exe: warmed up; the game starts again");
            self.restart(Then::Play);
        } else {
            tracing::warn!(mark = %mark.display(), "first start: the warmed mark could not be written; the game goes on, no restart");
            self.note = "已预热，但标记写入失败：本次继续运行".to_owned();
        }
    }

    fn read_imports(&mut self) {
        let picked = self.imports.get(self.import_at).cloned();
        self.imports = crate::save_share::share().map(|s| crate::save_share::exports(&s)).unwrap_or_default();
        self.import_at = picked.and_then(|p| self.imports.iter().position(|n| *n == p)).unwrap_or(0);
    }

    fn export_save(&mut self) {
        let (Some(data), Some(share)) = (crate::save_share::data(), crate::save_share::share()) else {
            self.note = "本次启动不知道存档目录".to_owned();
            return;
        };
        let name = format!("save {}", crate::save_share::stamp());
        match crate::save_share::export(&data, &share, &name) {
            Ok(to) => {
                tracing::info!(to = %to.display(), "settings menu: save exported");
                self.note = format!("已导出到 SAVES：{}.ZIP", shown_name(&name));
                self.read_imports();
            }
            Err(e) => {
                tracing::warn!(error = %e, share = %share.display(), "settings menu: save not exported");
                self.note = if e.kind() == std::io::ErrorKind::NotFound {
                    "没有可导出的内容：游戏还没存档"
                } else {
                    "导出失败：游戏文件夹无法写入"
                }
                .to_owned();
            }
        }
    }

    fn import_save(&mut self) {
        let (Some(data), Some(share)) = (crate::save_share::data(), crate::save_share::share()) else {
            self.note = "本次启动不知道存档目录".to_owned();
            return;
        };
        let Some(name) = self.imports.get(self.import_at).cloned() else {
            self.note = "没有可导入的存档：请先放进 SAVES".to_owned();
            return;
        };
        if let Err(e) = crate::save_share::stage(&data, &share, &name) {
            tracing::warn!(error = %e, name, "settings menu: save import not staged");
            self.note = if e.kind() == std::io::ErrorKind::NotFound {
                "导入失败：该压缩包里没有存档"
            } else {
                "导入失败：压缩包损坏或不是存档"
            }
            .to_owned();
            return;
        }
        tracing::info!(name, "settings menu: save import staged; put in place at the next start");
        self.note.clear();
        self.restart_as(Then::Play, true);
        if !self.note.is_empty() {
            self.note = "已导入，但重启失败：请现在关闭游戏".to_owned();
        }
    }

    fn reset(&mut self) {
        if let Some(path) = settings_file() {
            let _ = std::fs::remove_file(path);
        }
        self.note = "已重置，下次启动恢复默认".to_owned();
    }

    fn change_and_save(&mut self, i: usize, step: isize) {
        self.change(i, step);
        if self.save() && live(&ITEMS[i]) {
            self.note = "已保存，现已生效".to_owned();
        }
    }

    pub(super) fn frame(&mut self) {
        self.warmup();
        let (pressed, generation) = {
            let mut keys = MENU_KEYS.lock().unwrap_or_else(|e| e.into_inner());
            (std::mem::take(&mut *keys), PAD_GENERATION.load(Ordering::Relaxed))
        };
        if pressed.is_empty() {
            if Self::open() {
                let notches = crate::take_settings_menu_wheel_notches();
                if notches != 0 && !self.binds.as_ref().is_some_and(|b| b.waiting.is_some()) {
                    let dir = if notches > 0 { -1 } else { 1 };
                    for _ in 0..notches.unsigned_abs().min(64) {
                        if self.picking {
                            let n = self.imports.len() + 1;
                            self.import_at = (self.import_at as isize + dir).rem_euclid(n as isize) as usize;
                        } else if let Some(b) = self.binds.as_mut() {
                            let n = binds::ROWS.len() + 1;
                            b.at = (b.at as isize + dir).rem_euclid(n as isize) as usize;
                        } else {
                            self.at = self.step(dir);
                        }
                    }
                    self.changed = true;
                }
            }
            self.hear_binding();
            return;
        }
        let toggles = pressed.iter().filter(|key| matches!(key, MenuKey::Pad(VK_F1))).count();
        for event in pressed {
            let vk = match event {
                MenuKey::Keyboard(vk) => vk,
                MenuKey::Pad(vk) if focused() && generation == PAD_GENERATION.load(Ordering::Acquire) => vk,
                MenuKey::Pad(_) => continue,
            };
            let open = Self::open();
            if open && vk == VK_ESCAPE && let Some(b) = self.binds.as_mut() {
                if b.waiting.take().is_none() {
                    self.binds = None;
                }
                self.note.clear();
                self.changed = true;
                continue;
            }
            if open && self.picking && vk == VK_ESCAPE {
                self.picking = false;
                self.note.clear();
                self.changed = true;
                continue;
            }
            if vk == VK_F1 || (open && vk == VK_ESCAPE) {
                crate::SETTINGS_MENU_OPEN.store(!open && vk == VK_F1, Ordering::Relaxed);
                self.note.clear();
                self.picking = false;
                self.binds = None;
                if !open {
                    self.read_imports();
                    if let Some(i) = ITEMS.iter().position(|item| item.var == "VICTORY_VEHICLE_AUTO_CENTER") {
                        self.values[i] = if get(ITEMS[i].var) == "1" { "1" } else { "" }.to_owned();
                    }
                }
                self.changed = true;
                continue;
            }
            if !open {
                continue;
            }
            let confirmed = [CONFIRM_PRELOAD, CONFIRM_CLEAR, CONFIRM_IMPORT].contains(&self.note.as_str());
            if confirmed {
                self.note.clear();
            }
            if self.picking {
                let (n, back) = (self.imports.len() + 1, self.import_at >= self.imports.len());
                match vk {
                    VK_UP => self.import_at = (self.import_at + n - 1) % n,
                    VK_DOWN => self.import_at = (self.import_at + 1) % n,
                    VK_RETURN if back => self.picking = false,
                    VK_RETURN if !confirmed => self.note = CONFIRM_IMPORT.to_owned(),
                    VK_RETURN => self.import_save(),
                    _ => {}
                }
                self.changed = true;
                continue;
            }
            if let Some(b) = self.binds.as_mut() {
                let n = binds::ROWS.len() + 1;
                let sensitivity = binds::ROWS.get(b.at).is_some_and(|(name, _)| *name == binds::SENSITIVITY);
                if b.waiting.is_none() {
                    match vk {
                        VK_UP => b.at = (b.at + n - 1) % n,
                        VK_DOWN => b.at = (b.at + 1) % n,
                        VK_RETURN if b.at == binds::ROWS.len() => self.binds = None,
                        VK_LEFT | VK_RIGHT if sensitivity => {
                            self.note = match b.sensitivity(if vk == VK_LEFT { -1 } else { 1 }) {
                                Some(v) => format!("鼠标灵敏度：{v}"),
                                None => "无法写入 BINDINGS.INI".to_owned(),
                            };
                        }
                        VK_RETURN if !sensitivity => {
                            let label = binds::ROWS[b.at].1;
                            b.listen();
                            self.note = format!("请按键或鼠标键：{label}").chars().take(COLUMNS as usize).collect();
                        }
                        _ => {}
                    }
                }
                self.changed = true;
                continue;
            }
            match vk {
                VK_UP => self.at = self.step(-1),
                VK_DOWN => self.at = self.step(1),
                VK_LEFT if self.at < ITEMS.len() => self.change_and_save(self.at, -1),
                VK_RIGHT if self.at < ITEMS.len() => self.change_and_save(self.at, 1),
                VK_RETURN if ITEMS.get(self.at).is_some_and(|i| i.var == BINDS) => match binds::Binds::open() {
                    Some(b) => {
                        self.binds = Some(b);
                        self.note.clear();
                    }
                    None => BINDS_OFF.clone_into(&mut self.note),
                },
                VK_RETURN if self.at < ITEMS.len() => self.change_and_save(self.at, 1),
                VK_RETURN => match self.at - ITEMS.len() {
                    SAVE_RESTART => {
                        if self.save() {
                            self.restart(Then::Play);
                        }
                    }
                    SAVE_NEXT => {
                        self.save();
                    }
                    SAVE_QUIT => {
                        if self.save() {
                            tracing::info!("settings menu: saved, closing the game");
                            #[cfg(windows)]
                            unsafe {
                                use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
                                TerminateProcess(GetCurrentProcess(), 0);
                            }
                            std::process::exit(0);
                        }
                    }
                    PRELOAD if !confirmed => self.note = CONFIRM_PRELOAD.to_owned(),
                    PRELOAD => {
                        if self.save() {
                            self.restart(Then::Preload);
                        }
                    }
                    CLEAR if !confirmed => self.note = CONFIRM_CLEAR.to_owned(),
                    CLEAR => {
                        if self.save() {
                            self.restart(Then::ClearShaders);
                        }
                    }
                    RESET => self.reset(),
                    EXPORT => self.export_save(),
                    IMPORT => {
                        self.read_imports();
                        self.import_at = 0;
                        self.picking = true;
                    }
                    _ => crate::SETTINGS_MENU_OPEN.store(false, Ordering::Relaxed),
                },
                _ => {}
            }
            self.changed = true;
        }
        if toggles != 0 {
            PAD_TOGGLES.fetch_sub(toggles, Ordering::Release);
        }
        self.hear_binding();
    }

    pub(super) fn draw(&mut self, host: &Host, list: &HostList, back: &ID3D12Resource, (width, height): (u32, u32), format: DXGI_FORMAT) {
        if self.failed {
            return;
        }
        let open = Self::open();
        let line = if open { None } else { fps_line() };
        if !open && line.is_none() {
            return;
        }
        #[cfg(feature = "diagnostics")]
        let _ours = crate::replay::record::unrecorded();
        let pct = scale_pct(height);
        if self.buffers.as_ref().is_none_or(|b| (b.format, b.pct) != (format, pct)) {
            std::mem::forget(self.buffers.take());
            self.buffers = Buffers::new(host, format, pct);
            self.failed = self.buffers.is_none();
            self.changed = true;
        }
        if self.painted != line {
            self.painted = line.clone();
            self.changed = true;
        }
        let Some((bw, bh, bpitch)) = self.buffers.as_ref().map(|b| (b.width, b.height, b.pitch as usize)) else { return };
        let pic = if self.changed {
            self.changed = false;
            match &line {
                Some(l) => Self::render_pill(l, bw, bh, pct, format, bpitch),
                None => self.render_menu(bw, bh, pct, format, bpitch),
            }
        } else {
            None
        };
        let Some(buffers) = &mut self.buffers else { return };
        if let Some(p) = pic {
            buffers.upload(p);
        }
        let (w, h) = match &line {
            Some(_) => pill_size(pct),
            None => (buffers.width, buffers.height),
        };
        let (w, h) = (w.min(width), h.min(height));
        let margin = s(10, pct);
        let (x, y) = if line.is_some() {
            (margin.min(width.saturating_sub(w)), margin.min(height.saturating_sub(h)))
        } else {
            ((width - w) / 2, (height - h) / 2)
        };
        let list = &list.list;
        unsafe {
            if std::mem::take(&mut buffers.fresh) {
                if std::mem::replace(&mut buffers.used, true) {
                    crate::barstat::rb(list, &[transition(&buffers.card, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COPY_DEST)]);
                }
                list.CopyResource(&buffers.card, &buffers.uploads[buffers.turn].0);
                crate::barstat::rb(list, &[transition(&buffers.card, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            }
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&buffers.card),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: format,
                            Width: buffers.width,
                            Height: buffers.height,
                            Depth: 1,
                            RowPitch: buffers.pitch,
                        },
                    },
                },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(back),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            let part = D3D12_BOX { left: 0, top: 0, front: 0, right: w, bottom: h, back: 1 };
            list.CopyTextureRegion(&to, x, y, 0, &from, Some(&part));
        }
    }
}

mod binds {
    use std::path::PathBuf;
    use std::sync::atomic::Ordering::Relaxed;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

    pub(super) const SENSITIVITY: &str = "Sensitivity";
    pub(super) const ROWS: [(&str, &str); 21] = [
        ("MoveUp", "前进"),
        ("MoveDown", "后退"),
        ("MoveLeft", "左移"),
        ("MoveRight", "右移"),
        ("RT", "RT（射击、加速）"),
        ("LT", "LT（瞄准、刹车）"),
        ("A", "A（确认）"),
        ("B", "B（返回）"),
        ("X", "X"),
        ("Y", "Y（上下车）"),
        ("LB", "LB"),
        ("RB", "RB"),
        ("LS", "左摇杆按下"),
        ("RS", "右摇杆按下"),
        ("Menu", "菜单"),
        ("View", "视图"),
        ("DpadUp", "十字键上"),
        ("DpadDown", "十字键下"),
        ("DpadLeft", "十字键左"),
        ("DpadRight", "十字键右"),
        (SENSITIVITY, "鼠标灵敏度"),
    ];

    pub(super) struct Binds {
        file: PathBuf,
        text: String,
        pub(super) at: usize,
        pub(super) waiting: Option<[bool; 256]>,
    }

    impl Binds {
        pub(super) fn open() -> Option<Binds> {
            let file = PathBuf::from(std::env::var_os("VICTORY_MNK_BINDINGS")?);
            let text = std::fs::read_to_string(&file).ok()?;
            Some(Binds { file, text, at: 0, waiting: None })
        }

        pub(super) fn value(&self, name: &str) -> String {
            self.text.lines().find_map(|l| setting(l, name)).map(|v| v.trim().to_ascii_uppercase()).unwrap_or_default()
        }

        pub(super) fn set(&mut self, name: &str, value: &str) -> bool {
            let text = with(&self.text, name, value);
            let written = std::fs::write(&self.file, &text).is_ok();
            if written {
                self.text = text;
                crate::MNK_BINDINGS_CHANGED.fetch_add(1, Relaxed);
            }
            written
        }

        pub(super) fn sensitivity(&mut self, step: isize) -> Option<String> {
            let now = self.value(SENSITIVITY).parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.135);
            let next = format!("{:.3}", (now + 0.015 * step as f32).clamp(0.015, 1.5));
            self.set(SENSITIVITY, &next).then_some(next)
        }

        pub(super) fn listen(&mut self) {
            self.waiting = Some(held());
        }

        pub(super) fn heard(&mut self) -> Option<u8> {
            let was = self.waiting.as_mut()?;
            let now = held();
            let key = (1..255).find(|&vk| now[vk] && !was[vk] && !matches!(vk, 0x1B | 0x70)).map(|vk| vk as u8);
            *was = now;
            if key.is_some() {
                self.waiting = None;
            }
            key
        }
    }

    fn held() -> [bool; 256] {
        let mut down = [false; 256];
        for (vk, d) in down.iter_mut().enumerate().skip(1).take(254) {
            *d = unsafe { GetAsyncKeyState(vk as i32) } < 0;
        }
        down
    }

    fn setting<'a>(line: &'a str, name: &str) -> Option<&'a str> {
        let (k, v) = line.split('#').next()?.split_once('=')?;
        k.trim().eq_ignore_ascii_case(name).then_some(v)
    }

    fn with(text: &str, name: &str, value: &str) -> String {
        let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let mut out: Vec<String> = Vec::new();
        let mut done = false;
        for line in text.lines() {
            if setting(line, name).is_some() {
                if !done {
                    out.push(format!("{name} = {value}"));
                    done = true;
                }
                continue;
            }
            out.push(line.to_owned());
        }
        if !done {
            out.push(format!("{name} = {value}"));
        }
        out.join(end) + end
    }

    pub(super) fn name(vk: u8) -> String {
        match vk {
            b'A'..=b'Z' | b'0'..=b'9' => (vk as char).to_string(),
            1 => "鼠标左键".into(),
            2 => "鼠标右键".into(),
            4 => "鼠标中键".into(),
            5 => "鼠标4键".into(),
            6 => "鼠标5键".into(),
            8 => "退格".into(),
            9 => "Tab".into(),
            13 => "回车".into(),
            16 => "Shift".into(),
            17 => "Ctrl".into(),
            18 => "Alt".into(),
            32 => "空格".into(),
            37 => "左方向键".into(),
            38 => "上方向键".into(),
            39 => "右方向键".into(),
            40 => "下方向键".into(),
            _ => format!("0x{vk:02X}"),
        }
    }
}