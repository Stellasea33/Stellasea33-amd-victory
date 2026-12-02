# VIctory 在 NVIDIA 显卡上

> **本仓库是 AMD 改编版（本机 RX 7900 XT）**：参考 `eikkapine/victory-amd` 的做法，把超分换成 AMD FidelityFX（FSR 3.1），帧生成换成 AMD FSR 3 帧生成，并把 DLSS 相关入口从菜单、命令行和下载流程里去掉。差异与实测记录见 `D:\victory\适配说明.md`。
> 现在的搭配是：**FSR 3 超分（游戏内 1280×720 → 1920×1080 由主机端 FidelityFX 放大）+ FSR 3 帧生成 2 倍**，实测窗口标题从 `40 fps` 变成 `frame gen 80 fps`。
> 下面正文仍是上游 NVIDIA 分支的说明，DLSS 部分在本版不可用。

> **遇到问题要反馈？** 请把出错那次运行的**两份**日志都附上。没有它们我们只能靠猜。下面列的默认路径，把 `%LOCALAPPDATA%` 粘贴到文件资源管理器的地址栏就能打开。如果设置了 `VICTORY_HOME`，就到那里的 `logs` 目录找。`victory.exe config` 会显示崩溃日志当前使用的 `data_dir`。
>
> 1. **运行日志**，位于 `%LOCALAPPDATA%\victory\logs\`：最新的一份 `Stellasea33-amd-victory-play-<date>-<time>-<number>.log`（由 `victory.exe` 产生），或 `Stellasea33-amd-victory-<date>-<time>.log`（由脚本启动器产生）。窗口启动时会在 `Log: ...` 那一行显示它的路径。
> 2. **崩溃日志**：`%LOCALAPPDATA%\VIctory\data\7952987A\crashes.log`；如果那次运行留下了崩溃日志，还有 `%LOCALAPPDATA%\VIctory\data\7952987A\temp\` 下一份最新的 `victory-<date>-<time>-<number>.crash.log`。
>
> 另外请说明你用的显卡、Windows 版本（10 还是 11）以及发行版。
>
> 很多报错在 [docs/troubleshooting.md](docs/troubleshooting.md) 里已经有答案：先去那里查。

## 帧生成：你的显卡支持哪一种

| 显卡 | 帧生成 | 限制 |
| --- | --- | --- |
| GeForce RTX 40 与 RTX 50 | **DLSS 帧生成** | RTX 40 上为 2x；要超过 2x（最高 6x）需要 RTX 50 |
| GeForce RTX 20 与 RTX 30 | **AMD FSR 3 帧生成**，或者**通过 [MFG Unlocker](https://github.com/dashdogy/MFG-Unlocker) 模组实现 DLSS 多帧生成（MFG）**（F1、MFG UNLOCKER；见[下文](#mfg-unlocker)） | FSR 3：**最高 2x**。MFG Unlocker：第三方模组，既不是 NVIDIA 制作也不由其支持，本分支同样没有制作也没有提供支持；NVIDIA 自家只在 RTX 40 及以后提供 DLSS 帧生成。这些卡上无论用不用它，DLSS 放大都能正常工作，所以 Series X 配置档没有问题 |
| 其他显卡（不支持 DLSS） | **没有** | 两种主机配置上，FSR 3 帧生成都要求开启 DLSS 放大 |

- **每次启动游戏都会告诉你**你的显卡跑的是哪一种，跑不了的话也会说明原因，显示在画面上方、持续 30 秒（控制台窗口里也有）。
- **F1 菜单的 FRAME GEN TYPE**：AUTO（显卡支持就用 DLSS，否则用 FSR 3）、DLSS，或 FSR 3（RTX 40/50 上也可以选，看你偏好）。FRAME GENERATION 则负责把它关掉或打开。
- 两种主机配置上，FSR 3 都要求开启 DLSS 放大（Series S 上 1280x720 以外的画面同样如此；关掉 DLSS 时，启动信息会说明关掉了什么）。
- FSR 3 需要 AMD 的 FidelityFX DLL（`amd_fidelityfx_loader_dx12.dll` 和 `amd_fidelityfx_framegeneration_dx12.dll`，约 30 MB）。它们是 AMD 的文件，不属于本程序。在不支持 DLSS 帧生成的显卡上（或在 F1 里选了 FSR 3 时），`victory.exe` 首次启动会问一次是否从 AMD 自己的 GitHub 下载它们（即 FidelityFX SDK）；事后再下载可用 `victory.exe get-fsr`，脚本启动器则用 `Get-AMD-FSR.cmd`。每个文件都会与本分支测试时使用的副本比对，并且只加载带 AMD 有效签名的版本。放在 `victory.exe` 旁边的 `fidelityfx` 文件夹，或设置 `VICTORY_FIDELITYFX_DIR`，同样可用。

## 快速上手：怎么运行

**最省事的办法：一个文件，无需编译**

1. 从[最新发行版](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/latest)下载 `victory.exe`。
2. 把它放进**你自己的转储**目录——该作 Xbox Series 版本 v1.0.2.1 的文件夹，与 `game_scarlett_master.exe` 放在一起。
3. 双击运行。Windows 可能提示发布者未知（该文件没有签名）：点“更多信息”，再点“仍要运行”。

游戏内 **F1** 菜单每一项设置的作用与代价，都在 [F1 菜单：每项设置详解](#the-f1-menu-every-setting-explained)里说明。

按键提示只跟随 F1 里的设置，不做任何自动侦测：默认是 Xbox 按键提示；把 CONTROLS 设为 KEYBOARD，或打开 MOUSE AND KEYBOARD 时，换成键盘按键。动画式的长按提示仍保留原有图标。使用自定义的鼠标键盘绑定文件时，仍显示手柄的图案。

- 首次启动会问一次是否从 NVIDIA 自己的 GitHub 下载 NVIDIA 的 DLSS 与帧生成文件（约 70 MB）。它们是 NVIDIA 的文件，不属于本程序；选“否”游戏照样能跑，用它自带的放大，没有帧生成。
- 设置、存档、缓存、日志以及 NVIDIA 和 AMD 的文件都放在 `%LOCALAPPDATA%\victory` 下。唯一的例外是 Windows 10。它自带的 Direct3D 12 只到着色器模型 6.5，而游戏转换后的着色器需要 6.6。没有 6.6，游戏会黑屏，几秒内就退出。所以那里的首次启动会提议获取微软较新的 Direct3D 12 运行时（D3D12 Agility SDK，`D3D12Core.dll`，约 22 MB，来自 nuget.org）。它会放进 `victory.exe` 旁边的 `D3D12` 文件夹。`victory.exe get-d3d12` 可手动做同一件事，`Get-D3D12.cmd` 为你自己编译的版本做（放进 `target\release\D3D12`）；`victory.exe play` 会在该文件夹缺失、且没有设备支持着色器模型 6.6 时运行它。该文件会校验微软的签名和实测过的 SHA-256。
  Windows 11 则继续用它自带的运行时。如果已经存在 `D3D12` 文件夹（例如来自某个重打包版或别的教程，1.618、1.620），就按其中 `D3D12Core.dll` 的版本使用。在 v2026.11.27.6 之前，那个版本必须是 1.614，否则 Windows 会以 `0x887E0003` 拒绝 Direct3D 12（.4 和 .5 里的修复没有生效）。
- 想换到别的盘，在 PowerShell 里设 `$env:VICTORY_HOME = 'E:\VIctory Data'`，然后在同一个窗口运行 `.\victory.exe config`，确认缓存和存档目录。要让它对以后的启动一直生效，运行 `setx VICTORY_HOME "E:\VIctory Data"`，再从“开始”菜单开一个新终端。请用仓库之外的绝对路径。VIctory 会自动创建缺失的目录，已有的文件留在原来的位置。想继续使用已有的存档，可以在游戏关闭时复制 `data` 文件夹，或把 `VICTORY_DATA_DIR` 指向原有的文件夹。
- `VICTORY_CACHE_DIR` 与 `VICTORY_DATA_DIR` 分别覆盖 `victory.toml` 中对应的 `[paths]` 条目。这些条目优先于 `VICTORY_HOME` 下的 `cache` 与 `data` 默认值。除非设置了 `VICTORY_CACHE_DIR`，Pareto 启动器使用 `cache-pareto`。显卡驱动和第三方 SDK 各自管理自己的内部缓存，与此无关。
- 需要 Windows 10 或 11、32 GB 或以上内存、一块 SSD，以及一张驱动较新的 NVIDIA GeForce RTX 显卡。本仓库及其发行版不含任何游戏文件。
- **每个新版本的首次启动都会先把所有着色器生成一遍。** 新的 `victory.exe` 在开启 DLSS 帧生成时，首次启动大约只有 14 fps，之后恢复正常。所以首次启动会在游戏出第一帧之前转换并构建所有着色器，在控制台上说明这一点，然后按平常的帧率运行。这要花一些时间，而对该版本只发生一次（`%LOCALAPPDATA%\victory\warmed` 里会留一个标记）。旧的做法——先跑十秒再重启游戏——仍然保留：`--set VICTORY_WARMUP_RESTART=10`。
- <a id="mfg-unlocker"></a>**RTX 20 和 30 显卡：DLSS 多帧生成（MFG）可以通过 [MFG Unlocker](https://github.com/dashdogy/MFG-Unlocker) 模组实现。** 本分支支持加载它，但模组是别人做的：NVIDIA 既没有制作也不提供支持（NVIDIA 的 DLSS 帧生成面向 RTX 40 及以后），本分支同样没有制作也没有提供支持，我们自己也没在 RTX 20 或 30 上测过。它是可选项，默认关闭：**F1、MFG UNLOCKER、ON**，然后重启。开启后，下次启动会自行从该模组自己的 GitHub 发行版下载（v1.7.2，约 5 MB，会对照作者公布的 SHA-256 校验），放进 `%LOCALAPPDATA%\victory\mfg-unlocker`，之后每次启动都会加载。不重命名、不复制任何文件。每次启动都会加载它，`victory play` 与经它启动的 Steam 一样。它解锁的是 DLSS 帧生成，所以**必须开启 DLSS，且让 FRAME GENERATION 处于 2X 或更高**；关掉帧生成，或选了 FSR 3 时，模组会被略过而不是白加载，启动信息里也会说明。生成的帧只出现在游戏本体里、且游戏窗口处于前台时——标题画面和加载过程中都没有。此时启动提示显示为 `FRAME GEN: DLSS, UNLOCKED BY A MOD`。在 RTX 20 或 30 上，首次启动还会问一次（除非输入 y，否则默认选“否”）。`victory.exe get-mfg` 可手动下载。模组会在 `victory.exe` 旁边写自己的 `RTXMFG-...` 日志和设置，按 Backspace 打开它的菜单。启动提示会写“UNLOCKED BY A MOD”，日志里也会记录它已被加载。如果游戏崩溃或帧生成失效，在 F1 里关掉它（或在 `%LOCALAPPDATA%\victory\victory-settings.txt` 里加上 `VICTORY_MFG_UNLOCKER=`）。在这些卡上，完全受支持的途径是 FSR 3 帧生成（2x）。把模组的 `winmm.dll` 副本放在 `victory.exe` 旁边也照样能用。
- RTX 20 和 30 显卡还可以跑 [DLSS Enabler](https://www.nexusmods.com/site/mods/757)（同样不是我们的；已在 RTX 2080 上试过）：按 Streamline 的计数，帧生成可从 2x 到 6x。它需要四步设置，且有已知缺陷，详见该模组自己的说明。
**在有多块显卡的 PC 上选择显卡**

如果 VIctory 选到的显卡不是你想要的，在包含 `victory.exe` 的文件夹里打开 PowerShell。设置 `VICTORY_ADAPTER`，并在同一个窗口中启动。

```powershell
$env:VICTORY_ADAPTER = 'RTX 5070 Ti'
.\victory.exe
```

把 `RTX 5070 Ti` 替换为你显卡名称中一段有辨识度的文字。VIctory 会使用名称包含该文字（忽略大小写）的第一个硬件适配器。如果没有名称匹配，就使用默认选择。在运行日志中查看 `host device on the card` 一行的 `adapter` 字段，即可知道它选了哪块显卡。

**在游戏内**

在 F1 中，**CONTROLS** 可选 Auto、Keyboard、Gamepad 或 DualSense (Native)。保存并重启后生效。Auto 保留混合输入行为。Keyboard 使用键盘模拟手柄。对于 Auto 和 Keyboard，鼠标捕获仍是独立的一项设置。Gamepad 接受 XInput，在没有 XInput 时使用原生 Sony HID。DualSense (Native) 通过 USB 或蓝牙读取原版 DualSense 和 DualSense Edge，即使存在虚拟 XInput 手柄也照常读取。

- **F1** 打开设置菜单（方向键 + Enter，或鼠标悬停；左键点击 `<`/`>`/操作项，右键返回/关闭，滚轮滚动）：DLSS、帧生成、帧率上限、`VEHICLE AUTO-CENTER` 等。
- 要在 F1 中用手柄导航，启动前设置 `VICTORY_MENU_PAD=menu`。用键盘，或在输入软件里映射到 F1 的一个备用手柄按键打开 F1。在槽位 0 的实体手柄上，D-pad 上下选择行，左右更改其值，A（Cross）确认，B（Circle）返回。选择 **STATS PANEL (F3)** 可开关 F3。
- 若还要用 L3+R3 打开或关闭 F1，使用 `VICTORY_MENU_PAD=1`。在两个摇杆被按下（重叠）的 250 ms 内同时按下它们。松开两个摇杆即可重新布防。当游戏使用该手柄时，两次按压都会以原始采样送达游戏，因此这个快捷键也可能触发游戏内的绑定。如果游戏使用该组合，请改用 `menu` 并配一个专门的 F1 绑定。
- 手柄导航默认关闭。只有在 F1 处于打开、聚焦且没有待处理的手柄开关操作时，新的导航按键才会被接收。已被消费的按压会被扣留，直到松开或失去焦点。在后台时，整个手柄信号直通。其他手柄槽位、模拟摇杆和扳机都直通。
- 在鼠标键盘模式下，菜单仍可读取槽位 0 的 XInput 手柄，而游戏继续使用键盘鼠标输入。在 **Key Bindings** 中，用 A 选中一行，然后按键盘按键或鼠标按钮完成绑定。B 取消待绑定操作，或返回 Settings。
- **F3** 显示统计面板（帧率、帧生成、绘制次数、GPU 与显存数据）。
- **手柄**：Xbox（XInput）手柄、PlayStation 4 和 5 手柄，以及通用 HID 手柄（DirectInput 手柄），例如标称“PC Controller”或“USB Gamepad”的杂牌 USB 手柄（测试用的是 DragonRise “PC Controller”，0079:0126）。只要连着 Xbox 手柄，就会优先读取它。通用手柄不支持震动。其按键采用 PlayStation 式布局（Logitech 和 Nintendo 手柄沿用各自厂牌惯用的编号，此处未测试）。摇杆飞行杆或方向盘也会被当作手柄读取；如果某个设备会自行移动视角，关闭通用手柄（见下文）。如果你的手柄识别错误，在命令提示符中运行 `victory.exe pads`，依次按下每个按键：它会显示每个按键发出的编号。然后在 `%LOCALAPPDATA%\victory\victory-settings.txt` 中添加一行 `VICTORY_PAD_BUTTONS=`，填入 A,B,X,Y,LB,RB,LT,RT,View,Menu,LS,RS 对应的编号（A 是下方按键）。默认值为 `VICTORY_PAD_BUTTONS=3,2,4,1,5,6,7,8,9,10,11,12`。`VICTORY_GENERIC_PADS=0` 关闭通用手柄（`VICTORY_DUALSENSE=0` 只关闭 PlayStation 手柄）。
- **F8** 实时开关载具视角自动回正的绕过（默认处于绕过状态；`VICTORY_VEHICLE_AUTO_CENTER=1` 或 **F1 > VEHICLE AUTO-CENTER** 可重新启用）。
- **F9** 手动开关鼠标光标捕获；**`[`** / **`]`** 以 15% 为一档降低/提高鼠标灵敏度。
- **原生 1:1 鼠标瞄准与键盘控制**（默认 `VICTORY_NATIVE_MOUSE=1`；设为 `=0` 则回退到 `VICTORY_MOUSE_CAPTURE`）：
  - **视角与菜单**：原始鼠标位移以 1:1 驱动视角弧度，并沿用原生 ADS/缩放比例；在暂停菜单、地图、商店/模态界面以及 **F1** 覆盖层上会自动释放/恢复光标（点回界面内即可重新锁定，不会开火或瞄准）。
  - **世界地图**（默认 `VICTORY_MENU_MOUSE=1`）：用 `LMB`（超过 4 px 阈值后）或 `MMB` 拖动，以光标为锚点 1:1 平移；`LMB` 点击 = `A`（选择 / 路标），`MMB` 点击 = `X`，`RMB` = `B`（返回），滚轮 = 以光标为中心的原生缩放，`Mouse4`/`Mouse5` = `LB`/`RB` 标签页。
  - **游戏内菜单**（默认 `VICTORY_MENU_MOUSE=1`）：鼠标悬停选择菜单项，`LMB` = `A`（选择），`RMB` = `B`（返回），滚轮 = 快速 D-pad `Up` / `Down`，`Mouse4`/`Mouse5` = `LB` / `RB` 标签页。
  - **步行 / 飞行器**：`WASD` 移动/俯仰，`LMB` = RT（开火），`RMB` = LT（瞄准），`MMB` / `H` / `Ctrl` = R3，`Shift` / `F` = L3，`Space` / `Enter` = A，`R` / `Backspace` = B，`X` / `Y`，`Q` = LB，`E` = RB，`Esc` = Menu，`Tab` = View，方向键 = D-pad（未接手柄时，`IJKL` 与 `Z`/`C` 同样驱动模拟右摇杆和扳机）。
  - **径向轮盘（`Q`）**：移动鼠标选择扇区；滚动鼠标滚轮通过 `RT` / `LT` 循环切换子槽位物品（`VICTORY_WHEEL_SCROLL_INVERT=1` 反转滚轮方向）。
  - **驾驶（非飞行器载具）**：`W` = RT（油门），`S` = LT（刹车/倒车），`A`/`D` 转向，`LShift`/`LCtrl` 俯仰前后（摩托/船只），`Space` = A，`E` = RB（手刹），`F` = L3（喇叭），`MMB` = R3（后视）；径向轮盘关闭时，`RMB` = LB / `LMB` = RB。
  - **可调环境变量**：`VICTORY_MOUSE_SENS`（默认 `0.0015`）、`VICTORY_MOUSE_INVERT_Y=1`、`VICTORY_WHEEL_SENS`（默认 `0.008`）、`VICTORY_WHEEL_SCROLL_INVERT=1`、`VICTORY_MAP_DRAG_SENS`（默认 `2.5`）、`VICTORY_MAP_DRAG_INVERT=1`、`VICTORY_MENU_MOUSE=0`、`VICTORY_VEHICLE_AUTO_CENTER=1`、`VICTORY_NATIVE_MOUSE=0`。关闭原生瞄准后，原有的 **F1 > MOUSE AND KEYBOARD** 模式使用 `bindings.ini` 中的自定义按键和灵敏度。

**改为自行编译**

安装 [Rust](https://rustup.rs) 和 [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)，勾选“使用 C++ 的桌面开发”，然后在 PowerShell 中：

```powershell
git clone https://github.com/trustno1-coder/VIctory-NVIDIA
cd VIctory-NVIDIA
cargo build --release -p victory --bin victory
.\target\release\victory.exe play "D:\Games\MyDump\game_scarlett_master.exe"
```

把最后一行中 **你自己** 的 `game_scarlett_master.exe` 路径填进去。首次启动会构建兼容层，需要几分钟。

**通过 Steam 启动（支持手柄）**

不在 Steam 中启动的游戏既拿不到 Steam 覆盖层，也用不了 Steam Input，而 Stadia 手柄正需要后者（通过蓝牙连接时它是通用 HID 手柄，不是 XInput；正是 Steam Input 把它变成该作读取的虚拟 Xbox 手柄）。由 Steam 自行启动 `victory.exe`：

1. 在 Steam 中依次点 **Games → Add a Non-Steam Game → Browse**，选择你的 `victory.exe`（编译后为 `target\release\victory.exe`，或发行版中的那份），然后点 **Add Selected Programs**。可按需重命名（右键，Properties）。

2. 右键它，选 **Properties → Launch Options**，在其中填入 `play` 以及 **你自己** 的 `game_scarlett_master.exe` 路径：

   ```
   play "D:\Games\MyDump\game_scarlett_master.exe"
   ```

   开关以 `--set NAME=VALUE` 的形式跟在后面，例如 `play "D:\Games\MyDump\game_scarlett_master.exe" --set VICTORY_AMBIENT=0.8`。若 `victory.exe` 与 `game_scarlett_master.exe` 放在同一目录，则无需启动选项。

3. 手柄：在 Steam **Settings → Controller** 中，开启 **Steam Input for Xbox/PlayStation controllers** 和 **Generic Gamepad Configuration Support**（Stadia 手柄属于通用手柄，正是第二项让 Steam Input 为它接管）。从 Steam 启动游戏，并在其手柄设置中选择一个手柄模板。

   游戏必须从 Steam 启动才有效：Steam Input 只能作用于 Steam 自己启动的游戏。先配对手柄（Stadia：长按 **Stadia** + **Y** 直到指示灯闪烁；Windows：设置 → 蓝牙），并在 Settings → Controller 下确认 Steam 已列出它。

   如果游戏里没有任何手柄响应，用 `... --set VICTORY_GAMEPAD_LOG=1` 启动一次：日志（`%LOCALAPPDATA%\victory\logs`，即控制台在 `Log:` 一行指明的文件）会按手柄槽位说明是哪条 XInput 路径响应、手柄发来了什么，或者根本没有手柄响应。

   **F1 的 MOUSE AND KEYBOARD（`VICTORY_MNK=1`）会完全关闭手柄读取**——改为由鼠标和键盘代替手柄，此时 Stadia 手柄和 Steam Input 的虚拟手柄都不会被读取。要用手柄，请在 F1 中关闭 MOUSE AND KEYBOARD（启动时控制台的 `mouse/keyboard on: ...` 一行会标明它是否开启）。

- 整条调用链都由 Steam 启动（它的 PowerShell、脚本、`victory.exe`、该作），因此 Steam 会认为游戏正在运行，并在游戏窗口关闭前一直保留覆盖层和 Steam Input。
- F1 菜单保存的设置仍存放在脚本保存的位置（该文件夹下的 `victory-settings.txt`），因为这里运行的是同一个脚本。
- **改用发行版下载**：如果 `victory.exe` 就在你的转储目录里，把 *它* 添加到 Steam，无需启动选项——不带参数启动时，它会运行同目录下的该作。不过它的开关是内置启动器自带的，且其 F1 菜单保存到 `%LOCALAPPDATA%\victory\victory-settings.txt`。

完整的选项、要求和细节见[如何运行](#how-to-run-it)。

本分支基于 [VIctory](https://github.com/Marvisak/VIctory)，一个兼容层，可在 Windows 上直接运行由**你**提供文件的 Xbox Series 游戏，本分支针对 **NVIDIA RTX** 显卡调优。

> **本仓库不含任何游戏文件、代码或素材。** 你需要自行持有合法获得的该作副本。本仓库与该作的开发商或发行商无关，也未获得其或 NVIDIA 的背书。详见 [docs/asset-policy.md](docs/asset-policy.md)。

<a id="the-f1-menu-every-setting-explained"></a>

## F1 菜单：每项设置详解

游戏中按 **F1** 打开设置菜单。使用方向键和 Enter，或鼠标操作。**左右方向键**更改当前高亮的设置。在 PAGE 一行上则用于翻页。菜单底部三行说明当前高亮行的作用。

- **改动会即时保存**到 `%LOCALAPPDATA%\victory\victory-settings.txt`（或 `VICTORY_HOME`）。
- **多数设置在下次启动时生效。** 使用 **SAVE AND RESTART NOW** 可立即应用。下文标注 *live* 的设置会立即生效。
- **琥珀色显示的值**表示你已将其从默认值改过。
- 本指南适用于 **v2026.11.30.04 及之后版本**。该版本将菜单拆分为多个页面，并新增了 PRESETS 和 STATS PANEL 页面。更早的发行版把大部分相同行项放在一长串列表中。

**默认值**是全新安装时的初始值，也是 RESET ALL TO PLAY DEFAULTS 所恢复的值。预设会更改它所设定的那些行项。

**Performance** 列的含义：

- **Faster** 或 **slower** 表示对帧率的影响。
- **GPU** 表示该设置改变显卡承担的工作量。
- **CPU** 表示它改变处理器承担的工作量。
- **RAM** 和 **VRAM** 表示它改变内存占用。

要找出*你的*帧率受什么限制，打开 **WHAT LIMITS FPS (F2)**。它会指出瓶颈所在（显卡、CPU，或仍在构建的着色器），并给出调整建议。

### 每个页面通用

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| **PRESETS** | CUSTOM, ULTRA PERFORMANCE, LOW, MEDIUM, HIGH, VERY HIGH, MAX (HIGHEST QUALITY) | **CUSTOM** | 一次性设定分辨率、主机档位、DLSS、光线追踪和光照各行（见下表）。之后更改其中任意一行，它都会回到 CUSTOM。需要重启。 | 单项中影响最大的杠杆。ULTRA PERFORMANCE 帧数最高、内存占用最少。MAX 负载则最重，远超其他档位。 |
| **PAGE** | PICTURE, LIGHTING, MEMORY, FRAME GENERATION, DISPLAY AND INFO, STATS PANEL, CONTROLS, TOOLS, ADVANCED | **PICTURE** | 当前显示哪一组设置。不保存。菜单始终在 PICTURE 页打开。 | 无。 |

各预设的设定如下：

| 预设 | 主机档位 | 分辨率 | DLSS | 光线追踪 | 光照行项 | 重绘纹理 |
| --- | --- | --- | --- | --- | --- | --- |
| ULTRA PERFORMANCE | Series S | 960x540 | Performance | Off | Off（光照估算、反射估算、雾上限和灰色阴影提升全部关闭） | Off |
| LOW | Series S | 960x540 | Performance | Off | On | Off |
| MEDIUM | Series S | 1280x720 | Quality | Off | On | Off |
| HIGH | Series X | 1920x1080 至 2560x1440 | Quality | Off | On | Off |
| VERY HIGH | Series X | 2560x1440 | DLAA（原生） | Software | On | Off |
| MAX | Series X | 3840x2160 | DLAA（原生） | Hardware | On | 每 4 帧 |

ULTRA PERFORMANCE 还会保持较低的内存占用。水面光照以及未纳入的两个通道（见 LIGHTING）在所有预设中都保持默认值。

### 画面（PICTURE）

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| **RESOLUTION** (Series X) | 2560X1440, 1920X1080 TO 2560X1440, 3840X2160 | **2560X1440** | 游戏的渲染尺寸。“1920x1080 to 2560x1440”以 1080p 渲染，再以 1440p 显示结果。 | 最大的 GPU 开销之一。1440p 渲染的像素量约为 1080p 的 1.8 倍；4K 为 1440p 的 2.25 倍，显存占用也高得多。 |
| **RESOLUTION** (Series S) | 1280X720 (THE GAME), 1113X626, 960X540, 640X360 (ARMS FLICKER) | **1280X720 (THE GAME)** | Series S 档位分辨率；显示画面为 1920x1080。除 720 外都需要 DLSS（720 = Quality，626 = Balanced，540 = Performance，360 = Ultra Performance）。Series S 上不可用 DLAA：会导致游戏启动时中断。 | 越小越快。避免 640x360：人物手臂会闪烁。 |
| **CONSOLE** | SERIES X, SERIES S (FASTER) | **SERIES X** | 游戏认为自己运行在哪台 Xbox 上。Series X 细节更多、视距更远、纹理更大。Series S 是删减版。 | **Series S 在 GPU、CPU、内存和显存上负载轻得多**。8 GB 显存显卡或较慢的 PC 上建议使用。Series X 画面更好。 |
| **DLSS** | QUALITY, BALANCED, PERFORMANCE, ULTRA PERFORMANCE, DLAA (NATIVE), OFF | **QUALITY** | NVIDIA 放大。游戏先渲染较小的画面，再由 DLSS 重建为全尺寸。DLAA 以全尺寸渲染，只用 DLSS 平滑边缘。需要 RTX 显卡。OFF 原样显示游戏渲染的画面。 | Quality > Balanced > Performance > Ultra Performance，画质从最好到最快。DLAA 是最慢的 DLSS 模式（原生分辨率），也最锐利。OFF 没有额外开销，但不做放大。 |
| **DLSS MODEL** | DEFAULT, AUTO (BY MODE), K, J, M, L | **DEFAULT** | 用哪个 DLSS 模型做放大。DEFAULT 是游戏自带的模型。AUTO 按 NVIDIA 对各模式的推荐选择：Performance 用 M，Ultra Performance 用 L，其余用 K。 | 锐利度和拖影上的差异很小。较新的模型（K、M、L）会多花一点 GPU 时间。 |
| **RAY TRACING** | OFF, SOFTWARE, HARDWARE | **OFF** | 游戏的光线追踪光照、阴影和反射。SOFTWARE 在着色器中运行它们。HARDWARE 在显卡 RT 核心上运行，目前仍是试验性质。OFF 时由 LIGHT ESTIMATE 代替。 | 无论哪种方式 **GPU 开销都很大**。HARDWARE 还会占用更多显存（Max 档超过 10 GB）。OFF 是最快的，远胜其他。 |
| **GPU** | AUTO，随后是 PC 中的每一块显卡 | **AUTO** | 有多块显卡的 PC 上由哪块卡运行游戏。AUTO 使用接显示器的那块卡，否则用显存最大的那块。 | 如果 AUTO 选错，手动选择你最快的显卡。 |
| **FRAME RATE CAP** | NONE, 120, 60, 30 (THE GAME) | **NONE** | 每秒显示的最高帧数。30 是主机的运行帧率。 | 一个你的 PC 始终能够达到的上限，可保持帧节奏平稳，让显卡更凉更安静。它永远不会提高帧率。 |

<a id="lighting"></a>

### 光照（LIGHTING）

之所以有这些设置，是因为没有光线追踪时，游戏会留下一些没有光照的地方。它们用来弥补光线追踪本应提供的效果。

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| **LIGHT ESTIMATE** | 0.8, 1, 0.5, OFF | **0.8** | 为游戏原本靠光线追踪照亮、现在无法使用光线追踪的地方提供光照。数值越高，阴影处和室内越亮。设为 OFF 时，房间和阴影会暗得多。 | 极小。 |
| **GRAY SHADOW LIFT** *(live)* | 0% (OFF) 到 100% (MAX)，步进 10% | **0% (OFF)** | 在绘制 HUD 之前提亮画面中最暗的像素。适用于屏幕上看起来过暗的场景。 | 无。 |
| **NEUTRAL PROBE LIGHT** | ON, OFF | **OFF** | 光照估算找不到光照时，用中性灰色光替代带色偏的光。开启光线追踪，或关闭 LIGHT ESTIMATE 时无效。 | 无。 |
| **REFLECTION ESTIMATE** | ON, OFF | **OFF** | 反射显示一个替代内容来代表原本会反射的景物，而不只是天空。可能产生奇怪的颜色：反射看起来不正常时请关闭。 | 极小。 |
| **FOG CAP** | 1, 1.5, 2, NONE | **1** | 雾与霾允许达到的最亮程度。数值越低，雾越不会发亮。NONE 保持游戏原本的雾效。 | 无。 |
| **WATER LIGHT** | OFF, ON | **OFF** | ON 按水深照亮水体。OFF 使水更暗、更偏蓝。默认关闭，因为在部分显卡上 ON 会在水下显示深色块状物。 | OFF 略快一点。 |
| **FACE RELOCATION AND HEAT HAZE** | LEFT OUT, RUN (SLOWER, SMEARS) | **LEFT OUT** | 游戏的两道处理：一道调整人脸，另一道绘制热浪扭曲。默认跳过，因为在部分显卡上它们会破坏画面（出现拖糊）。 | LEFT OUT 更快。 |
| **REPAINTED TEXTURES** | OFF, EVERY FRAME, EVERY 4 FRAMES | **OFF** | 以多高频率查找游戏未声明就重绘的纹理（屏幕、动态标牌）。频率越高，变化显现得越早。 | **占用 CPU 时间**：EVERY FRAME 开销最大。OFF 使用常规检查。 |

### 内存（MEMORY）

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| **VIDEO MEMORY LIMIT** | AUTO, 4 GB, 6 GB, 8 GB, 10 GB, 12 GB | **AUTO** | 游戏计划使用的最大显存（VRAM）。AUTO 取 Windows 报告的显卡可用容量。设低一些可为其他程序留出空间（浏览器、录屏、Discord），但纹理可能加载得更晚。 | 开着其他程序时若出现卡顿或“内存不足”崩溃，把它设为**低于**显卡容量。设得高于显卡容量没有帮助。 |
| **SOFT VIEWS (NO CUT FREEZES)** | ON, OFF | **ON** | 游戏在两个地址映射的内存以副本形式保存，而不是作为 Windows 视图——后者会在过场动画切换画面时冻结游戏。 | ON 避免冻结。会多占用一点内存。 |
| **TEXTURE NO WAIT** | ON, OFF | **ON** | 仍在加载的纹理先用已到达的部分显示，而不是等待全部加载完成。 | ON **卡顿更少**。纹理可能短暂模糊。 |
| **SKIP BIG COPY-BACKS** | ON, OFF | **ON** | 着色器写入大缓冲的数据保留在显卡上，而不是每帧回传 PC。 | ON **更快**。仅在排查画面是否缺失部分内容时设为 OFF。 |

### 帧生成（FRAME GENERATION）

帧生成在游戏自身的帧之间补充生成的帧。动作看起来更平滑，但游戏本体并不会跑得更快，而且输入会有略多一点的延迟。

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| **FRAME GENERATION** | OFF, 2X, 3X, 4X, 5X, 6X (MOST) | **OFF** | 游戏每产生一帧，显示多少帧。2X 需要 RTX 40 或更新显卡（老显卡可用 FSR 3 或模组）。3X 及以上需要 RTX 50。 | 提升的是**显示**帧率，而不是游戏本体帧率。会占用一些 GPU 时间和显存。游戏本身已达到 30 fps 或以上时效果最佳。 |
| **FRAME GEN TYPE** | AUTO, DLSS, FSR 3 (OLDER CARDS), FSR 4 (EXPERIMENTAL) | **AUTO** | 使用哪种帧生成。AUTO 在 RTX 40 及以后显卡上选 DLSS，在老显卡上选 AMD FSR 3（仅 2x）。FSR 3 需要开启 DLSS 放大。 | DLSS 帧生成的帧节奏更平稳。FSR 3 可在 RTX 20 和 30 显卡上使用。 |
| **FRAME GEN PAUSED IN MOVIES** | OFF, ON | **OFF** | ON 在游戏播放视频时暂停帧生成。开放世界中游戏几乎每帧都在处理视频，所以 ON 可能导致帧生成一直处于关闭状态。 | 除非视频显示异常，否则保持 OFF。 |
| **MFG UNLOCKER (MOD, RTX 20/30)** | OFF, ON | **OFF** | 第三方模组，不是我们做的，可让 RTX 20 和 30 显卡运行 DLSS 帧生成。设为 ON 后，下次启动会从它的 GitHub 下载。NVIDIA 不提供支持：游戏出问题时请关闭它。 | 与 DLSS 帧生成相同，运行在 NVIDIA 未提供该功能的显卡上。 |
| **FORCE 3X ON RTX 40 (MOD)** | OFF, ON | **OFF** | 通过同一模组在 RTX 40 上实现 3x DLSS 帧生成。RTX 40 没有翻转计量，因此节奏不如 2x 平稳。 | 显示帧数更多，节奏平稳性更差。 |

### 显示与信息（DISPLAY AND INFO）

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| **WHAT LIMITS FPS (F2)** *(live)* | OFF, ON | **OFF** | 画面顶部有一行文字说明是什么拖慢了帧率（显卡、CPU，或仍在构建的着色器）以及可能的改善办法。游戏中按 **F2** 可开关。 | 可忽略。游戏运行缓慢时，这是首选的第一步。 |
| **FPS AT THE TOP** *(live)* | ON, OFF | **ON** | 屏幕顶部显示帧率和每帧耗时的那一行。 | 可忽略。 |
| **FULLSCREEN (NO BORDER)** | OFF, ON | **OFF** | ON 用无边框窗口铺满屏幕。OFF 是普通窗口，可以移动和调整大小。 | 没有实际差别。 |

### 统计面板（STATS PANEL）

游戏中按 **F3** 显示或隐藏面板。本页每一项都是 *实时* 生效的。

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| **STATS PANEL (F3)** | OFF, ON | **OFF** | 位于屏幕一角的数字面板。 |
| **SEE-THROUGH** | OFF (SOLID), 25%, 50%, 75% | **OFF (SOLID)** | 面板背景透出多少游戏画面。文字始终保持不透明。 |
| **FPS AND FRAME TIME** | SHOWN, HIDDEN | **SHOWN** | 每秒帧数、单帧耗时，以及最近最长的一帧（卡顿会在这里显现）。 |
| **CONSOLE AND BUILD** | SHOWN, HIDDEN | **SHOWN** | 游戏模拟的是哪台主机，以及本程序的哪个构建版本。 |
| **RESOLUTION, DLSS, RAYS** | SHOWN, HIDDEN | **SHOWN** | 绘制与显示的分辨率、DLSS 及其模型、帧生成，以及运行的光线追踪情况。 |
| **GPU TIME AND DRAWS** | SHOWN, HIDDEN | **SHOWN** | 显卡处理一帧耗时多久，以及游戏等待显卡多久。GPU 繁忙意味着显卡限制了帧率。还包含每帧绘制次数和跳过的绘制次数。 |
| **GAME RAM AND VRAM** | SHOWN, HIDDEN | **SHOWN** | 游戏使用的内存，以及在 Windows 分配给它的显存之外占用的显存，外加共享内存。 |
| **CPU USE AND FREE RAM** | SHOWN, HIDDEN | **SHOWN** | CPU 繁忙程度（游戏与整台 PC）、可用内存，以及还能提交多少内存。 |
| **PC SPECS (CPU, RAM, GPU)** | SHOWN, HIDDEN | **SHOWN** | 你的 CPU 及当前频率、内存（容量、频率、条数），以及 GPU 和显存。便于在问题反馈中截图留证。 |
| **GRAPHS** | SHOWN, HIDDEN | **SHOWN** | 最近两分钟的曲线图：fps、CPU 占用、内存、显存。 |
| **WHAT THE PANEL COSTS** | OFF, ON | **OFF** | 面板本身每帧占用多少微秒。供测试使用。 |


### 控制（CONTROLS）

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| **CONTROLS** | AUTO, KEYBOARD, GAMEPAD, DUALSENSE (NATIVE) | **AUTO** | AUTO 显示手柄按键提示；开启 MOUSE AND KEYBOARD 时显示键盘按键提示。KEYBOARD 让游戏始终识别键盘鼠标。GAMEPAD 和 DUALSENSE 仅限手柄；DUALSENSE 通过 USB 或蓝牙直接读取 PlayStation 5 手柄。 |
| **MOUSE CAPTURE** | OFF, ON | **OFF** | ON 在游戏过程中将鼠标限制在游戏窗口内并隐藏指针。 |
| **MOUSE AND KEYBOARD** | OFF, ON | **OFF** | ON 允许使用键盘鼠标游玩，并显示键盘提示。按键在 KEY BINDINGS 中设置（保存在 `%LOCALAPPDATA%\victory\bindings.ini`）。 |
| **KEY BINDINGS** | ENTER OPENS | **（无设置项：一个按钮）** | 打开操作及其按键列表。选中一项，按 Enter，然后按新的按键或鼠标按钮。需要开启 MOUSE AND KEYBOARD（开启后需重启）。 |
| **VEHICLE AUTO-CENTER** *(live)* | OFF, ON | **OFF** | ON 会把镜头摇回你驾驶的车辆正后方。OFF 保持你转动后的镜头位置。 |
| **ENGLISH KEYBOARD** | OFF, ON | **OFF** | ON 在游戏窗口中使用英文键盘布局，避免其他语言的输入法占用按键。 |

以上各项均不影响性能。

### 工具（TOOLS：着色器、存档、重置）

| 操作 | 作用 |
| --- | --- |
| **PRELOAD SHADERS (RESTARTS THE GAME)** | 保存进度、关闭游戏，在重新启动前构建它所知的全部着色器。这可能需要一段时间，但此后游玩中的卡顿会少得多。按两次 Enter 确认。除非选择此项，否则着色器**不会**被预载。 |
| **CLEAR SHADER CACHE (RESTARTS THE GAME)** | 删除已构建的着色器并重新开始。更新后画面异常时使用它。在着色器重新构建完成前（或预载完成前）会有卡顿。 |
| **RESET ALL TO PLAY DEFAULTS** | 删除已保存的设置：下次启动恢复默认值。游戏存档会保留。 |
| **EXPORT SAVE** | 把游戏存档复制到游戏旁边的 `Saves` 文件夹，打包成可分享的 zip。设置绝不会包含在内。 |
| **IMPORT SAVE** | 从该 `Saves` 文件夹读取存档。 |

以下几项出现在每一页：

| 操作 | 作用 |
| --- | --- |
| **CLOSE** | 关闭菜单。更改已保存。 |
| **SAVE AND CLOSE GAME** | 保存设置并退出。自上次游戏内存档以来的进度将丢失。 |
| **SAVE AND RESTART NOW** | 保存设置并立即重启游戏，使设置当下生效。自上次游戏内存档以来的进度将丢失。 |
| **SAVE FOR NEXT START** | 保存设置，留待下次启动生效（反正更改会在你做出时即时保存）。 |

### 高级（ADVANCED：供测试用）

以下各项用于切换主机工作在 PC 上的翻译方式中的不同部分。**默认值是经过测试、对大多数 PC 最快的设置。** 仅为排查问题时改动某一项；若无改善，改回原值。

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| **EARLY DEPTH TEST** | ON, OFF | **ON** | 像主机上一样，被其他像素遮挡的像素在着色之前就被剔除。 | ON **更快**。OFF 仅供测试。 |
| **RELAY (SPEED, TRIANGLES)** | 2, 1, 0 OFF | **2** | 从独立线程把游戏的绘制工作发送给显卡。档位越高越快。在部分 PC 上可能出现破碎三角形：出现时请降低档位。 | 2 的 **CPU** 时间最少。 |
| **CARD STEPS** | 2, 1, 0 OFF | **2** | 过去会让 CPU 等待显卡的步骤按顺序在显卡上完成。画面异常时请降低档位。 | 2 **更快**（CPU 等待更少）。 |
| **CONSTANTS AFTER PLACED COPIES** | OFF, ON | **OFF** | 读取刚由副本写入内容的填充操作直接从显卡取数，而不等待。 | 在部分 PC 上更快。属测试项。 |
| **NARROW GPU BARRIERS** | OFF, ON | **OFF** | GPU 各项工作之间的等待只覆盖实际用到的部分，而不是全部。 | 可能更快。画面异常时请设为 OFF。 |
| **INDIRECT BATCH** | 2, 1, 0 OFF | **2** | 交由显卡自行计算的绘制按批发送。档位越高，批量越大。画面出现缺失时请降低档位。 | 2 **更快**（CPU 占用更少）。 |
| **CARD COMPARES FROM (KB)** | 64, 1024 | **64** | 低于此大小（KB）的游戏缓冲，其改动在显卡上而非 CPU 上检查。64 会在显卡上检查更多缓冲。 | 64 的 **CPU** 占用更少，**显存**略多。 |
| **CONSTANTS HEAP IN PLACE** | OFF, ON | **OFF** | 游戏的小型图形堆直接位于显卡内存中，而不是以副本形式存在。 | 属测试项。画面异常时请设为 OFF。 |
| **THIN LISTS** | ON, OFF | **ON** | 游戏的绘制调用记录在本程序自己的线程上。帧生成需要此项或 ASYNC SUBMIT。 | 通常**更快**。 |
| **JOIN PARTS** | 8, 1 (OFF) | **8** | 游戏工作中的多少个部分合并为一批发送给显卡。8 发送的批次更少、每批更大。 | 8 的 **CPU** 占用更少。 |
| **ASYNC SUBMIT (FRAME GEN WITHOUT THIN)** | OFF, ON | **OFF** | 显卡工作从独立线程按顺序发送。可在关闭 THIN LISTS 时运行帧生成。 | 仅在关闭 THIN LISTS 时需要。 |

### 快速建议

- **卡顿？** 先开启 WHAT LIMITS FPS (F2)。
  - 如果显示**显卡（GPU）**：先关闭 RAY TRACING，再降低 RESOLUTION 或使用 DLSS QUALITY/PERFORMANCE，然后尝试 SERIES S。
  - 如果显示**CPU**：SERIES S 帮助最大。分辨率和 DLSS 作用不大；帧生成只能让动作更平滑，不能加快游戏。
- **新版本最初几分钟卡顿**：TOOLS > PRELOAD SHADERS。
- **8 GB 显卡出现卡顿或崩溃**：使用 SERIES S，保持关闭 RAY TRACING，并把 VIDEO MEMORY LIMIT 设为略低于显卡容量。
- **画面过暗**：把 LIGHT ESTIMATE 调到 1，或使用 GRAY SHADOW LIFT。
- **反射颜色异常**：关闭 REFLECTION ESTIMATE。
- **更新后画面异常**：TOOLS > CLEAR SHADER CACHE；若仍异常，再执行 RESET ALL TO PLAY DEFAULTS。

<a id="every-victory_-setting"></a>

## 全部 VICTORY_ 设置项

F1 菜单所能更改的每一项，以及更多内容，都是名为 `VICTORY_...` 的设置。本清单列出全部设置，按 F1 页面分组。**默认值均经过测试**：大多数玩家从不需要改动这里的任何内容，值得调整的设置都已收录在 F1 菜单中。这里的设置用于尝试别人建议的解决办法，或排查问题。

**如何更改：**

- 在 `%LOCALAPPDATA%\victory\victory-settings.txt` 中添加一行 `VICTORY_NAME=value`（F1 菜单保存设置的文件；若不存在则创建）。删除该行即可恢复默认。
- 或者用 `victory.exe --set VICTORY_NAME=value` 启动游戏（需要多项时重复 `--set`）。
- 已在 Windows 环境变量中设置的项，优先级高于以上两种方式。
- 设置在游戏启动时读取：更改后请重启。

**默认值**指什么都不改动时 `victory.exe` 所采用的初始值。*未设置*表示除非添加该项，否则处于关闭状态。**性能**列使用与 F1 指南相同的措辞：帧率**更快**或**更慢**，以及 **GPU**、**CPU**、**内存**或**显存**，说明影响的方面。*未测量*表示尚无人测过。

标注 *Advanced* 的设置已经调好：仅为排查问题时改动某一项，若无改善，改回原值。每个分组末尾是只增加日志或仅供测试的设置；它们不改变游戏玩法。

<details><summary><b>Picture and upscaling</b>（画面与放大，27 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_ADAPTER` | 显卡名称的一部分，例如 4070 | auto（未设置） | 在有多张显卡的 PC 上决定由哪张运行游戏。Auto 使用显示器所接的显卡；否则选用显存最大的一张。F1 中位置：PICTURE > GPU。 | auto 选错时，手动选你最快的显卡。 |
| `VICTORY_DLSS_PRESET` | 留空 = 默认，auto, e, f, j, k, l, m | default（未设置） | 放大使用哪个 DLSS 模型。Default 使用游戏自带模型；auto 按 NVIDIA 针对当前 DLSS 模式的建议选择；也可按字母挑选模型。F1 中位置：PICTURE > DLSS MODEL。 | 清晰度与拖影略有差异；较新的模型多占用一点 GPU 时间。 |
| `VICTORY_MENU_DLSS` | quality, balanced, performance, ultraperformance, dlaa, off | quality | F1 菜单保存的 DLSS 选项。游戏绘制较小的画面，由 DLSS 重建为全尺寸；DLAA 以全尺寸绘制；off 直接显示游戏绘制的画面。需要 RTX 显卡和 NVIDIA 的文件（下次启动时获取）。F1 中位置：PICTURE > DLSS。 | Quality > Balanced > Performance > Ultra Performance，画质从最好到最快；DLAA 是最慢的 DLSS 模式。 |
| `VICTORY_MENU_RES` | 1440, 1080to1440, 4k | 1440 | F1 菜单保存的 Series X 画面尺寸：2560x1440；以 1920x1080 绘制、以 2560x1440 显示；或主机原生 3840x2160。Series S 上忽略此项。F1 中位置：PICTURE > RESOLUTION。 | GPU 开销最大的项之一：4K 绘制的像素是 1440p 的 2.25 倍，显存占用也多得多。 |
| `VICTORY_MENU_S_RES` | 720, 626, 540, 360 | 720（游戏原生 1280x720） | F1 菜单保存的 Series S 绘制尺寸（显示画面为 1920x1080）。720 以外的尺寸需要 DLSS 并设定其模式：720 quality、626 balanced、540 performance、360 ultra performance；没有 DLSS 时回到 720。F1 中位置：PICTURE > RESOLUTION。 | 尺寸越小越快；360 时角色手臂会闪烁。 |
| `VICTORY_SHADOW_LIFT` | 0 到 0.3（0.03 = 菜单中的 10%） | 0（关） | 在绘制 HUD 之前提亮画面中最暗的像素。适用于屏幕上看起来过暗的场景。实时生效。F1 中位置：LIGHTING > GRAY SHADOW LIFT。 | 无。 |
| `VICTORY_COMPOSE_NAN` | 0 = off | on（未设置） | *Advanced.* 合成显示图层时，无效颜色值不会呈现为黑色。 | 未测量。 |
| `VICTORY_DEPTH_TWINS` | 0, stencil, nodepth | on（未设置） | *Advanced.* 着色器也会写入的深度纹理，会获得一个 PC 端可写入的颜色副本，来回复制。0 不生成副本（这些视图留空）；stencil 仅用于带模板部分的格式；nodepth 对此类格式的深度部分不生成副本。 | 未测量。 |
| `VICTORY_DLSS` | 1 = on | 存在 NVIDIA DLSS 文件且 DLSS 行不为 OFF 时，victory.exe 中为 1（开）；否则为关 | *Advanced.* 由 NVIDIA DLSS 而非游戏自带放大器完成放大。victory.exe 根据 F1 的 DLSS 行设置此项（并会询问一次是否下载 NVIDIA 文件，约 70 MB）；应改动那一行，而非此项。F1 中位置：PICTURE > DLSS。 | 相同输出尺寸下比 OFF 快，因为游戏绘制的画面更小（DLAA 除外）。 |
| `VICTORY_DLSS_JITTER` | x,y 乘数 | 1,1 | *Advanced.* 缩放或翻转提供给 DLSS 的相机抖动量，用于某次运行需要修正符号的情况。 | 无。 |
| `VICTORY_DLSS_MODE` | dlaa, quality, balanced, performance, ultraperformance | quality | *Advanced.* DLSS（或其他放大器）放大到全尺寸之前，游戏的绘制尺寸：quality 最大最清晰，ultraperformance 最小；dlaa 以全尺寸绘制。victory.exe 根据 F1 的 DLSS 行设置此项；在 Series S 以及全尺寸画面没有空间的位置（4K 输出），DLAA 变为 quality。F1 中位置：PICTURE > DLSS。 | Quality > Balanced > Performance > Ultra Performance，画质从最好到最快；DLAA 最慢。 |
| `VICTORY_DLSS_MV` | x,y 乘数 | 1,1 | *Advanced.* 缩放或翻转提供给 DLSS 的运动矢量，用于某次运行需要修正符号的情况。 | 无。 |
| `VICTORY_DLSS_RANGE` | 0 = off | on（未设置） | *Advanced.* 当驱动级 DLSS 覆盖（NVIDIA App）为每种模式返回其自定尺寸时，只要游戏画面尺寸在 DLSS 范围内，仍提供该模式。关闭此项画面可能黑屏。 | 未测量。 |
| `VICTORY_DLSS_REACTIVE` | 0 = off | on（未设置） | *Advanced.* 把游戏的反应遮罩提供给 DLSS。0 不提供。 | 未测量。 |
| `VICTORY_HDR_CLAMP` | 0 = off | on（未设置） | *Advanced.* 像主机一样，把着色器写入的颜色限制在主机的亮度范围内。0 允许超范围颜色通过。更改此项会重建着色器，重建完成前会有卡顿。 | 无。 |
| `VICTORY_NAN_SCRUB` | 0, 1 (1 = on) | victory.exe 中为 1，否则为关 | *Advanced.* 着色器写入的损坏颜色值（非数字或无穷大）变为 0。没有它时，这些值会显示为黑色斑块，经模糊和 DLSS 扩散到整个画面。它是着色器缓存键的一部分：更改会重建着色器。 | 未测量。更改会重建着色器缓存。 |
| `VICTORY_NATIVE_1440P` | 1 = on | Series X 为 2560x1440 时 victory.exe 中为 1（开）；否则为关 | *Advanced.* Series X 游戏输出 2560x1440 画面，而非其 3840x2160 画面。victory.exe 根据 F1 的 RESOLUTION 行设置此项；仅在已知零售构建版本和 Series X 下生效。F1 中位置：PICTURE > RESOLUTION。 | 比 4K 输出快：像素少得多，显存占用也更少。 |
| `VICTORY_NATIVE_4K` | 1 = on | off（未设置） | *Advanced.* Series X 以 3840x2160 输出，场景全尺寸绘制且不使用放大器（仅在关闭 DLSS 且不使用 1440p 输出时）。这样游戏会超出自身内存预算，除非调高 VICTORY_RT_HEAP_MB 和 VICTORY_SCENE_POOL_MB。 | 慢得多，显存占用也大得多。 |
| `VICTORY_NATIVE_SIZE` | WxH，例如 3440x1440（1280-7680 × 720-4320，须为 8 的倍数） | 2560x1440 | *Advanced.* 1440p 画面（Series X，RESOLUTION 2560X1440 或 1080P TO 1440P）的输出尺寸。宽于 2560 的尺寸可能使超过 2560 列的画面损坏（接缝、拖影），因此仅为测试而改动。 | 尺寸越大越慢，显存占用越多。 |
| `VICTORY_NATIVE_WIDE` | 1 = on | off（未设置） | *Advanced.* 1440p 画面采用主显示器的比例（例如 21:9 下 3440x1440，32:9 下 5120x1440），而非 2560x1440。默认关闭，因为更宽的画面会在 2560 列以外损坏（接缝、半个人头拖影）。 | 画面越宽越慢，显存占用越多。 |
| `VICTORY_PARTICLE_KNEE` | 0.0001 到 1 之间的数字 | off（未设置） | *Advanced.* 把某一种小粒子（灰尘）材质超过该亮度的高光压暗，同时保留颜色。针对过亮粒子的实验项。更改此项会重建着色器，重建完成前会有卡顿。 | 未测量。 |
| `VICTORY_PC_FSR` | 1 = on | off（未设置） | *Advanced.* 由 AMD 的 PC 端 FidelityFX 放大器按质量档尺寸完成游戏放大，替代 DLSS。FRAME GEN TYPE 为 FSR 4（实验性）时由 victory.exe 设置此项。F1 中位置：FRAME GENERATION > FRAME GEN TYPE。 | 未测量。 |
| `VICTORY_RENDER_1080P` | 1 = on | RESOLUTION 为 1920x1080 到 2560x1440 时由 victory.exe 设置；否则为关 | *Advanced.* Series X 以 1920x1080 绘制，显示 2560x1440 画面。开启 DLSS 时忽略此项：绘制尺寸由 DLSS 模式决定。victory.exe 根据 F1 的 RESOLUTION 行设置此项。F1 中位置：PICTURE > RESOLUTION。 | 更快：1440p 绘制的像素约为 1080p 的 1.8 倍。 |
| `VICTORY_SAMPLE_MASK` | 0 = off | on（未设置） | *Advanced.* 使用主机采样遮罩的绘制，像主机上一样丢弃遮罩排除的像素。0 绘制全部像素。 | 未测量。 |
| `VICTORY_STREAMLINE_PRESENT` | 1 = on | off（未设置） | *Advanced.* 使用 DLSS 且无帧生成时，交换链经由 Streamline，使其能看到每一次呈现。 | 未测量。 |

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_RENDERER_TEMPORAL` | 1 = on | off（未设置） | 未使用 DLSS 或帧生成时，游戏使用自带的时域放大，而非 FidelityFX（FSR 4）路径。在受支持的构建版本上，默认代码补丁已经这样做，因此此项仅供测试。 |
| `VICTORY_SCISSOR_TEST` | full | off（未设置） | 实验项：把游戏设置的每个裁剪矩形扩大到整个画面，用以判断缺失的墙壁是被绘制后裁掉了，还是根本没有绘制。会破坏其他位置的画面。 |

</details>

<details><summary><b>Frame generation</b>（帧生成，16 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_FORCE_MFG_RTX40` | 1 = on | off（未设置） | 在 RTX 40 显卡上：启用 MFG Unlocker 模组，并把 DLSS 帧生成从 2x 提升到 3x。若显卡仍只支持 2x，则保持 2x。下次启动生效。F1 中位置：FRAME GENERATION > FORCE 3X ON RTX 40 (MOD)。 | 显示帧数更多，但节奏不如 2x 平稳（RTX 40 没有翻转计量）。 |
| `VICTORY_MENU_FG_TYPE` | auto, dlss, fsr, fsr4 | auto | 使用哪种帧生成，即 F1 菜单保存的选项。Auto 在 RTX 40 及以后显卡上使用 DLSS，在老显卡上使用 AMD FSR 3（仅 2x）；FSR 3 需要开启 DLSS 放大；fsr4 为实验性，使用 AMD 的 PC 端放大器替代 DLSS。F1 中位置：FRAME GENERATION > FRAME GEN TYPE。 | DLSS 帧生成的帧节奏更平稳；FSR 3 可在 RTX 20 和 30 显卡上使用。 |
| `VICTORY_MENU_FRAMEGEN` | 0 (off), 2 to 6 | 0 (off) | F1 菜单保存的帧生成：游戏每产生一帧显示多少帧。2x 需要 RTX 40 或更新显卡（老显卡可用 FSR 3 或模组）；3x 及以上需要 RTX 50。若启动时帧生成已开启或已就绪，更改实时生效。F1 中位置：FRAME GENERATION > FRAME GENERATION。 | 提升显示帧率，而非游戏本体帧率；占用一些 GPU 时间和显存。游戏本身已达到 30 fps 时效果最佳。 |
| `VICTORY_MFG_UNLOCKER` | 1 = on | off（未设置）；RTX 20 和 30 显卡上会询问一次 | 第三方模组（MFG Unlocker），可让 RTX 20 和 30 显卡运行 DLSS 帧生成。开启后，会从作者的 GitHub 下载（约 5 MB），仅在 DLSS 帧生成开启或已就绪的启动时加载。NVIDIA 不提供支持：游戏出问题时请关闭它。F1 中位置：FRAME GENERATION > MFG UNLOCKER (MOD, RTX 20/30)。 | 与 DLSS 帧生成相同：显示帧数更多，占用一些 GPU 时间和显存。 |
| `VICTORY_MOVIE_GATE` | 0, 1 (1 = on) | off（未设置） | 游戏播放视频时暂停帧生成，因为它曾导致视频黑边闪烁。开放世界中游戏几乎每帧都在处理视频，因此这可能使帧生成一直关闭。F1 中位置：FRAME GENERATION > FRAME GEN PAUSED IN MOVIES。 | 开启后帧生成可能一直关闭；除非视频显示异常，否则保持关闭。 |
| `VICTORY_FG_BARS_CLEAR` | 1 = on | off（未设置） | *Advanced.* 设置了 VICTORY_FG_RECT 时：在 FSR 3 帧生成运行前，清除帧生成区域（电影黑边）之外的运动矢量和深度。 | 未测量。 |
| `VICTORY_FG_RECT` | top,bottom（像素或 %），或 auto | off（未设置：整个屏幕） | *Advanced.* FSR 3 帧生成作用的屏幕区域，例如在没有电影黑边时。auto 自行查找黑边（顶部和底部无运动矢量、深度平坦），镜头切换时恢复为整个屏幕。 | 未测量。 |
| `VICTORY_FRAMEGEN` | 1 = on | off（未设置） | *Advanced.* 为本轮启动配置 DLSS 帧生成（开启，或已就绪但关闭，以便 F1 在游戏中切换）。开启 DLSS 时由 victory.exe 根据 F1 的 FRAME GENERATION 行设置；需要 RTX 40 或更新显卡（或 MFG Unlocker 模组）。F1 中位置：FRAME GENERATION > FRAME GENERATION。 | 提升显示帧率，而非游戏本体帧率；占用一些 GPU 时间和 1.5 到 2 GB 显存。仅就绪但关闭时仍会损耗帧率。 |
| `VICTORY_FRAMEGEN_HUDLESS` | 0 = off | on（未设置） | *Advanced.* 使用帧生成（DLSS 或 FSR 3）时，把游戏绘制界面之前一刻截取的、不含界面的画面副本提供给帧生成。0 不提供该副本。 | 未测量。 |
| `VICTORY_FRAMEGEN_REARM` | 呈现次数；0 = 从不 | 90 | *Advanced.* 如果在要求更多帧的情况下，帧生成连续这么多次呈现都只在每个游戏帧显示一帧，则将其关闭再重新开启（约 5 秒）。 | 未测量。 |
| `VICTORY_FRAMEGEN_SNAPSHOT` | 1 = on | off（未设置） | *Advanced.* 使用 DLSS 帧生成时：在游戏另一道处理复用这些纹理之前，按 DLSS 看到的样子复制深度和运动矢量。 | 未测量。 |
| `VICTORY_FRAMEGEN_X` | 0 (ready but off), 2 to 6 | 未设置（帧生成关闭）；未设置此项而帧生成开启时为 2 | *Advanced.* 游戏每产生一帧显示多少帧。victory.exe 根据 F1 的 FRAME GENERATION 行设置此项；超过 2x 需要 RTX 50（或模组），并受显卡自身上限约束。F1 中位置：FRAME GENERATION > FRAME GENERATION。 | 数值越高显示帧数越多；游戏本体并不会跑得更快。 |
| `VICTORY_FSR_FRAMEGEN` | 1 = FSR 3, 4 = FSR 4 (experimental) | off（未设置） | *Advanced.* AMD FSR 帧生成，用于不支持 DLSS 帧生成的显卡。帧生成开启或就绪、且开启 DLSS 放大（非 DLAA）时，由 victory.exe 根据 FRAME GEN TYPE 设置；AUTO 下仅在 DLSS 帧生成不可用时运行。FSR 3 仅支持 2x。F1 中位置：FRAME GENERATION > FRAME GEN TYPE。 | 提升显示帧率，而非游戏本体帧率；占用一些 GPU 时间和显存。 |
| `VICTORY_FSR_STREAMLINE_PRESENT` | 1 = on | off（未设置） | *Advanced.* 使用 FSR 3 帧生成且 DLSS 已就绪时：FSR 的显示交换链经由 Streamline 创建，使 Streamline 能看到显示的帧。 | 未测量。 |
| `VICTORY_MOVIE_GATE_SCENE` | 0, 1 (0 = off) | 1 (on) | *Advanced.* 开启 VICTORY_MOVIE_GATE 时，绘制 3D 场景期间不暂停帧生成，以免场景中的电视或循环屏幕导致整个会话都关闭帧生成。0 则对任何视频都暂停。 | 无。 |

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_MFG_UNLOCKER_DLL` | 文件路径 | 加载时由 victory.exe 设为已下载的模组路径 | 内部项：游戏启动前要加载的 MFG Unlocker 文件。模组开启且帧生成开启或就绪时，victory.exe 自行设置此项；脚本启动器也会设置。 |

</details>

<details><summary><b>Lighting and ray tracing</b>（光照与光线追踪，38 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_AMBIENT_AIR` | 倍数（1、1.5、2 …）；留空或 0 = 不设上限 | victory.exe 中为 1，其余情况不设上限 | 以周围光照的倍数限制雾霭能达到的亮度。没有光线追踪时，室内空气会拾取天空的光（日落时呈一层褐色雾霭）；上限越低，雾越不容易发亮。F1 中也可设置：LIGHTING > FOG CAP。 | 无。 |
| `VICTORY_AMBIENT_CHROMA_SCRUB` | 1 = 开启 | off（未设置） | 清除未构建或过时的光照探针在纤细植被边缘留下的酸绿色、电青色斑点，同时保留日光、天空、水面、暖光与植物本色。如果树叶出现这类斑点，可尝试开启。 | 未测量。 |
| `VICTORY_AMBIENT_RT` | 下限,上限（如 0.7,1.5） | off（未设置） | 开启 RAY TRACING 时：保持光照估算运行，并把游戏的追踪间接光限制在估算值的下限到上限倍之间，这样在光线追踪结构部分有误的地方，房间不再闪烁或变黑。需要将 VICTORY_AMBIENT 设为一个数值（victory.exe 中为 0.8）。反射与雾仍由游戏自身处理。 | 未测量。 |
| `VICTORY_AMBIENT_SPECULAR` | 1 = 开启，或 占比[,sky]（sky 为 0 到 1） | victory.exe 中为 off（未设置） | 光线未命中任何物体的反射，改为显示反射方向上的光照估算，而不是天空。默认关闭，因为这些替补反射会拾取错误颜色（整辆车变绿或变紫）：如果反射看起来不对，就关掉它。F1 中也可设置：LIGHTING > REFLECTION ESTIMATE。 | 开销极小。 |
| `VICTORY_BVH_BUILDER` | 1 = 开启 | off（未设置） | 开启游戏自带的光线追踪（着色器中的软件光线追踪）：光线追踪光照、阴影与反射。关闭时由光照估算代替。若同时开启硬件光线追踪（VICTORY_HW_RT=1），则保留硬件光线追踪并关闭本项。F1 中也可设置：PICTURE > RAY TRACING。 | GPU 开销大，显存占用更多；关闭时速度明显最快。 |
| `VICTORY_HW_RT` | 0, 1（1 = 开启） | off（未设置） | 硬件光线追踪：游戏的追踪光照、阴影与反射运行在显卡的 RT 核心上（需要支持 DirectX Raytracing 1.1 的显卡）。仍处于试验阶段。若同时设置了 VICTORY_BVH_BUILDER=1，硬件光线追踪优先，软件构建器被关闭。F1 中也可设置：PICTURE > RAY TRACING (HARDWARE)。 | GPU 开销大，显存占用明显更多（Max 下超过 10 GB）。 |
| `VICTORY_LEAVE_OUT` | 16 位着色器哈希的逗号分隔列表，或留空 | victory.exe 中为 02384a60fda6f2d0,731a39171b568298（跳过面部重定位与热浪）；其余情况留空 | 程序跳过的着色器。默认跳过游戏的两个通道——面部重定位与热浪扭曲，它们在部分显卡上会造成画面拖糊。留空则运行它们。F1 中也可设置：LIGHTING > FACE RELOCATION AND HEAT HAZE。 | 跳过后更快：仅面部重定位通道每帧就占用 11.85 ms GPU 时间。 |
| `VICTORY_MIRROR_AMBIENT` | 0 到 16 的数值（0 = 关闭） | 1 | 没有光线追踪时，镜子里看到的房间除阳光外会是黑色。本项为镜子中的画面补充替补光照；数值越高越亮，0 关闭。 | 屏幕中出现镜子时多一个通道；未测量。 |
| `VICTORY_PROBE_NEUTRAL` | 大于 0、至多 2 的光照强度（F1 菜单用 0.3）；0 = 关闭 | off（未设置）；F1 菜单选 ON 时设为 0.3 | 光照估算找不到光照的位置，使用中性灰色光照，而非有色偏或过时的闪烁颜色。需要开启 LIGHT ESTIMATE；开启光线追踪时无效。F1 中也可设置：LIGHTING > NEUTRAL PROBE LIGHT。 | 无。 |
| `VICTORY_WATER_LIGHT` | 1 = 开启 | off（未设置） | ON 按水深为水面打光。OFF 让水面更暗、更偏蓝。默认关闭，因为在 32 通道显卡（NVIDIA）上，海面会出现暗块，且每帧约占用 15 ms 显卡时间。F1 中也可设置：LIGHTING > WATER LIGHT。 | OFF 更快（首次乘船时 25 fps 变为 30 fps，RTX 5070）。 |
| `VICTORY_ACTIVATE_RAYS` | 0 = 跳过该通道 | on（未设置：通道运行） | *高级。* 即使没有光线追踪，游戏的光照探针射线激活通道也会运行。0 按旧版本做法跳过它；此时主要由探针照亮的表面（墙上的纸张、眼睛）会带上品红或紫色色偏。 | 无：测试者的测量显示，跳过它没有带来帧率提升。 |
| `VICTORY_AMBIENT` | 数值（估算值占比，如 0.5、0.8、1）、0 或 off、constant:&lt;level> | victory.exe 中为 0.8，其余情况 off | *高级。* 光照估算：在关闭光线追踪时，根据屏幕画面推算出游戏通常用光线追踪照亮的位置所需的光照。数值越高，阴影处和室内越亮；off 会让房间和阴影暗得多。F1 中也可设置：LIGHTING > LIGHT ESTIMATE。 | GPU 开销极小。 |
| `VICTORY_AMBIENT_ONCE` | 1 = 开启 | off（未设置） | *高级。* 光照估算只计入游戏自身光线的一次反弹，不再把自身补充的光回馈进去。关闭时，浅色墙壁和灯具附近的房间可能过曝（0.8 时约为一次反弹的 1.9 倍）。 | 未测量。 |
| `VICTORY_AMBIENT_SHADE` | 强度,半径（米） | 1,0.6 | *高级。* 光照估算（无光线追踪时使用）中，褶皱与角落处阴影的深浅和范围。 | 未测量。 |
| `VICTORY_AMBIENT_SPECULAR_ALPHA` | 0 = 关闭 | on（未设置） | *高级。* 开启反射估算时，透明表面（玻璃、泡沫、水面尾流）也应用该估算。设为 0 时，暗室中的玻璃会映出明亮天空。 | 未测量。 |
| `VICTORY_AMBIENT_SPECULAR_BOUND` | 1 = 开启 | off（未设置） | *高级。* 开启反射估算时，在游戏未提供画面深度的位置也使用它，例如开场几分钟的办公室——否则皮肤、眼镜和眼睛会映出天空。 | 未测量。 |
| `VICTORY_BVH_BOUNDS` | 0 = 关闭 | on（未设置） | *高级。* 将光线追踪结构构建器的内存读写限制在其所处理的结构范围内，并把不可能的尺寸视为空。修改本项会使着色器重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_BVH_FENCES` | 0 = 关闭 | on（未设置） | *高级。* 通过内存屏障保证光线追踪结构构建器的共享更新按序执行。修改本项会使着色器重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_BVH_MISS` | 0, 1 | victory.exe 中为 1（开启），其余情况 off | *高级。* 关闭 RAY TRACING 时，游戏射线直接判定未命中，而不会遍历从未构建的光线追踪结构，从而避免错误光照（植物发紫或品红）。开启 RAY TRACING 时无效；开启 HARDWARE RAY TRACING 时始终生效。启用与未启用本项转换出的着色器分别缓存。 | 未测量。 |
| `VICTORY_BVH_NO_HIT` | 1 = 开启 | off（未设置） | *高级。* 光线追踪节点检测直接返回“未命中”，不读取任何内容。切勿在开启 RAY TRACING 时使用。启用本项转换出的着色器单独缓存。 | 未测量。 |
| `VICTORY_BVH_SIZES_WAIT` | 1 = 开启 | off（未设置） | *高级。* 开启 RAY TRACING 时，游戏继续执行前会等待请求光线追踪结构尺寸的提交完成。关闭后：它未能修复尺寸错误，反而使帧变慢。 | 更慢（一次运行中每帧 109 ms，对比 90 ms）。 |
| `VICTORY_BVH_SIZE_ANSWER` | 0 = 关闭 | on（未设置），光线追踪构建器运行时 | *高级。* 开启 RAY TRACING 时，游戏请求时写入每个压缩后光线追踪结构的尺寸，使其不会读到旧尺寸并覆盖相邻结构。0 保留构建器自身的返回结果。 | 未测量。 |
| `VICTORY_BVH_SIZE_COPY` | 1 = 开启 | off（未设置） | *高级。* 游戏对这些光线追踪结构尺寸的拷贝，在构建器存储完成后于显卡上进行，而不是取用游戏内存原先保存的字节。 | 未测量。 |
| `VICTORY_HW_RT_REFIT` | 0, 1（0 = 关闭） | 1（开启，配合硬件光线追踪） | *高级。* 开启硬件光线追踪时，移动物体的光线追踪结构每帧更新，而非从头重建。0 强制完全重建，用于排查光线追踪问题。 | 未测量。 |
| `VICTORY_LDS_FIRST_INIT` | 0 = 关闭 | on（未设置） | *高级。* 在水体体积光中，一个图块的第一个线程总是负责设置其共享值。0 仅按主机的方式处理，会在靠近地平线、岩石和船体的水面留下暗块。修改本项会使着色器重新构建，在重建完成前预计会有卡顿。 | 无。 |
| `VICTORY_LENT_HEAP` | 0, 1（0 = 关闭） | 1（开启） | *高级。* 游戏光线追踪结构构建器中未自带资源表的 GPU 任务，借用游戏最大的资源表。0 按旧做法丢弃这类任务。 | 未测量。 |
| `VICTORY_LOW_EARLY_MB` | 以 MB 为单位的数值 | 开启光线追踪构建器（VICTORY_BVH_BUILDER=1）时为 3200 MB，其余情况为 0 | *高级。* 启动时为光线追踪结构构建器预留地址空间，先于游戏占用。没有预留时，构建器找不到可用空间，反射会损坏或闪烁。 | 预留本身不占用内存，直到被使用。 |
| `VICTORY_MEMORY_NEAR` | 0 = 关闭 | on（未设置） | *高级。* 遍历游戏光线追踪结构的着色器，复用之前读取命中的内存页，不再重新查找。数据完全相同；0 用于测量查找开销。修改本项会使着色器重新构建，在重建完成前预计会有卡顿。 | 开启更快；未测量。 |
| `VICTORY_MEMORY_NO_WAIT` | 0, 1（1 = 开启） | off（未设置） | *高级。* 当按地址读取的光线追踪内存正在被另一个线程检查变更时，本次检查延后到后续绘制，而不是等待。从未被取用的内存仍会等待。 | 未测量；旨在减少等待。 |
| `VICTORY_RAYMISS_KEEP` | 0, 1（1 = 开启） | off（未设置：该程序被跳过） | *高级。* 没有光线追踪时，反射的“全部未命中”程序会让几乎每条射线拾取天空光，在低角度看到的地板上形成白色噪点。默认跳过该程序（水面保留自身逻辑）。1 重新启用它。 | 未测量。 |
| `VICTORY_RT_FAULT_KEEP` | 0 = 关闭 | on（未设置） | *高级。* 用于光线追踪：射线发现缺失的内存页按预算回收。0 使用旧的一次性预算 2,048 页。 | 未测量。 |
| `VICTORY_RT_FAULT_MB` | 以 MB 为单位的数值 | 1024 MB | *高级。* 用于光线追踪：可容纳射线发现缺失、随后为下一帧载入的页面的内存上限。 | 数值越高，内存占用越多。 |
| `VICTORY_RT_RESOLVE` | 1 = 开启 | off（未设置） | *高级。* 即使关闭光线追踪，也运行游戏的光线追踪解析着色器。没有光线追踪时它们不参与着色，只会占用着色器编译器，因此默认跳过。 | 更慢：需要构建更多着色器。 |
| `VICTORY_RT_SKIP_DEAD` | 1 = 开启 | off（未设置） | *高级。* 关闭光线追踪时：跳过仅为光线追踪结构供数据或追踪结构的计算通道（对应的蒙皮与毛发、探针与反射追踪），因为每条射线本来都会未命中。开启光线追踪时忽略本项。 | 更快（GPU 占用更低）；未测量。 |
| `VICTORY_RT_SKIP_GATHER_COPY` | 1 = 开启 | off（未设置） | *高级。* 关闭光线追踪时：同时跳过主探针收集/拷贝通道。开启光线追踪时忽略本项。 | 更快（GPU 占用更低）；未测量。 |
| `VICTORY_SHADOW_RAYS_LIT` | 1 = 开启 | off（未设置） | *高级。* 关闭光线追踪时，阴影射线与其他射线一样判定未命中。默认关闭：开启后阴影中的墙壁、皮肤和衣服上会出现网格状白点。修改本项会使着色器重新构建，在重建完成前预计会有卡顿。 | 无。 |
| `VICTORY_WATER_VOLUME_PORTALS` | 1 = 开启 | off（未设置） | *高级。* 作为试验，让另一个水体光照着色器也使用宽范围平移。修改本项会使着色器重新构建，在重建完成前预计会有卡顿。 | 未测量。 |

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_HW_RT_LIFT` | 0 = 关闭 | on（未设置） | 开启硬件光线追踪时：0 让每条射线都未命中，同时硬件路径的其余部分继续运行，用于判断崩溃来自光线追踪结构构建还是射线追踪。修改本项会使着色器重新构建，在重建完成前预计会有卡顿。 |

</details>

<details><summary><b>Memory and VRAM</b>（内存与显存，80 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_KEEP_RAM_GB` | 以 GB 为单位的数值 | off（未设置） | 至少在内存中保留这么多 GB 的游戏内存，避免 PC 内存不足时被 Windows 换到页面文件（曾导致游戏数分钟内半速运行）。其他程序会被优先换出；超出 PC 承受能力的数值会被拒绝并记入日志。 | 避免内存不足时长时间降速；留给其他程序的内存更少。 |
| `VICTORY_VRAM_BUDGET_MB` | 以 MB 为单位的数值（至少 2048） | Windows 给出的预算（未设置） | 游戏计划使用的显存上限。数值更低可为其他程序（浏览器、录制、Discord）在显卡上留出空间，并避免小显卡显存占满；纹理可能延后加载。F1 中也可设置：MEMORY > VIDEO MEMORY LIMIT。 | 若开着其他应用时出现卡顿或显存不足崩溃，把它设到低于显卡显存容量；高于显卡容量并无帮助。 |
| `VICTORY_ALIAS_TARGETS` | 1 = 开启 | off（未设置） | *高级。* 短时存在的渲染目标共享同一块物理显卡内存。默认关闭，因为会在画面中留下块状伪影。 | 显存占用更少，但会出现块状伪影。 |
| `VICTORY_ALLOCATOR_TRIM` | 0, 1 | victory.exe 中为 1（开启），其余情况 off | *高级。* 程序记录绘制命令的内存定期回收重置，让某个重载帧占用的内存得以归还。一次测量中，关闭时约有 2.3 GB 内存持续被占用。 | 内存占用更少。 |
| `VICTORY_ALLOCATOR_TRIM_S` | 秒，5 到 3600 | 30 秒 | *高级。* 开启 VICTORY_ALLOCATOR_TRIM 时：命令内存达到多久后回收重置，以及空闲列表保留多长时间。 | 未测量。 |
| `VICTORY_BUDGET_PACK` | 0, 1 | victory.exe 中为 1（开启），其余情况 off | *高级。* 游戏间接绘制按列表分配的小型缓冲区共享 64 KB 块，而不是各自独占一整块缓冲区（一处区域中 602 个缓冲区曾占用 37 MB）。 | 内存占用更少。 |
| `VICTORY_BURY_LAG` | 提交数量；0 = 不延后 | 64（内存 32 GB 及以下的 PC 为 16） | *高级。* 已释放的 GPU 对象延后多少个提交才真正释放（约两帧）。这避免了仍在使用的内存发生缺页故障而导致设备丢失。 | 0 有崩溃风险（设备丢失）；数值越高，已释放内存保留得稍久。 |
| `VICTORY_CARD_BUFFERS_MB` | 以 MB 为单位的数值 | 按显卡内存而定：至多 12 GB 时取其 18%（512-2048 MB），16 GB 显卡为 2048 MB，20 GB 及以上取四分之一（至多 8192 MB） | *高级。* 游戏缓冲区拷贝可占用的显卡内存上限。放不下的缓冲区留在 PC 内存中，CPU 需要为其承担更多工作。 | 数值越高，越多工作从 CPU 转移出去，显存占用也越多。 |
| `VICTORY_CARD_CPU_FILE` | 1 = 开启 | victory.exe 中为 1（开启），其余情况 off | *高级。* 游戏 GPU 缓冲区在 PC 端的拷贝保存在缓存的 cpu-mirrors 文件夹中的临时文件里，而非私有内存。这降低游戏从 Windows 提交的内存量；游戏关闭时这些文件会被删除。 | 提交的内存更少；缓存的文件页仍占用内存，并可能引发磁盘活动。 |
| `VICTORY_CARD_CPU_HEAP` | 1 = 开启 | off（未设置） | *高级。* 双面缓冲区拷贝的 PC 端保存在程序自身的可分页内存中，而非与显卡共享的内存。victory.exe 对此改用文件后备方式（VICTORY_CARD_CPU_FILE=1）。 | 共享 GPU 内存占用更少。 |
| `VICTORY_CARD_ROOM_FOR_BUFFERS` | 0 = 关闭 | on（未设置） | *高级。* 纹理队列在显卡上为尚未生成的缓冲区拷贝预留空间，使其在世界加载时不会被拒绝。一次测试中关闭后，帧时间从约 240 ms 升至 370-470 ms。 | 开启更快。 |
| `VICTORY_CARD_ROOM_FOR_TARGETS_MB` | 以 MB 为单位的数值（至多 8192）；0 = 不预留 | 3072 MB（8 GB 及以下显卡为 2560 MB） | *高级。* 纹理队列留给游戏尚未生成的渲染目标的空闲显卡内存。目标停止增长后即归还（见 VICTORY_CARD_ROOM_FOR_TARGETS_SETTLE_MS）。 | 数值越高，世界加载时纹理可能越延后；越低则有显存耗尽风险。 |
| `VICTORY_CARD_ROOM_FOR_TARGETS_SETTLE_MS` | 以 ms 为单位的数值；0 = 一直保留 | 20000 ms | *高级。* 渲染目标在此时长内未增长 64 MB 后，为其预留的空间归还给纹理。 | 一次测试中设为 0 时，数千个纹理一直在等待空间。 |
| `VICTORY_CARD_WINDOWS_IDLE_MS` | 以 ms 为单位的数值；0 = 默认值 | 0（PC 内存空闲时为五分钟） | *高级。* 保留在显卡上的一块游戏内存闲置多久后，其显卡空间让给下一块。 | 未测量。 |
| `VICTORY_CARD_WINDOWS_LATE` | 帧数（1 = 2 帧）；0 = 关闭 | off（未设置） | *高级。* 游戏内存块（顶点、索引、常量）要在此帧数内被使用过才分配显卡空间，按使用频率从高到低排序，而非按到达顺序。 | 未测量。 |
| `VICTORY_CARD_WINDOWS_MB` | 以 MB 为单位的数值；0 = 不分配 | 按显卡内存而定：20 GB 及以上为 5120 MB，12 GB 以上为 2560 MB，8 GB 起为 9%（至多 1024 MB），更低容量不分配 | *高级。* 可拷贝到显卡的游戏内存（顶点、索引、常量）上限，使绘制在显卡上读取，而非通过总线读取。纹理在空间占用上保持优先。 | 数值越大显存占用越多；绘制从显卡读取更快。 |
| `VICTORY_CARD_WINDOWS_PERCENT` | 50 到 97（百分比） | 20 GB 及以上为 91，12 GB 以上为 89，其余为 80 | *高级。* 此类游戏内存可占用的显卡内存预算比例上限。 | 数值越高，显存占用越多。 |
| `VICTORY_COMMIT_FLOOR_MB` | 以 MB 为单位的数值；0 = 关闭 | 4096 MB | *高级。* 若着色器编译会使剩余提交内存（内存加上页面文件仍可提供的部分）低于该数值，驱动推迟编译。编译期间内存耗尽时，驱动会结束游戏。 | 数值越高，显存不足崩溃越少，但等待的着色器越多。 |
| `VICTORY_COMMIT_GROWTH` | 0 = 关闭 | on（未设置） | *高级。* 把 Windows 页面文件尚可增长的部分计入空闲内存。0 只统计当前上限；曾出现内存空闲 23 GB 时程序仍认为内存不足、扣留纹理的情况。 | 0 可能导致纹理延后加载与卡顿。 |
| `VICTORY_DSTORAGE_BUFFER_BUDGET` | 以 MB 为单位的数值，0 = 不限上限 | 256 MB | *高级。* 所有加载工作线程合计在备用缓冲区中保留的内存上限。数值越高复用越多；0 不限上限，在核心较多的 PC 上可能占用超过 1 GB。 | 数值越高，内存占用越多。 |
| `VICTORY_DYNAMIC_SLOTS` | 槽位数量 | NVIDIA 上为 393,216（至多 524,288） | *高级。* 程序为自身描述符表保留的描述符槽数量。数量过少时，流入新区域会丢弃绘制（角色身上出现半透明斑块、画面重影）。 | 未测量。 |
| `VICTORY_EXACT_POOL_MB` | 以 MB 为单位的数值；0 = 不复用 | 320 MB（内存 32 GB 及以下为 256 MB，24 GB 以下为 64 MB） | *高级。* 为复用程序释放的精确拷贝缓冲区保留的内存上限。内存较少的 PC 上取值更小，以免占满显卡可能共享的内存。 | 数值越高，内存占用越多。 |
| `VICTORY_FETCH_STEPDOWN` | 0 = 关闭 | on（未设置） | *高级。* 内存不足时，用于取回着色器写入结果的缓冲区逐级缩小；若一块都无法创建，则跳过去回，游戏继续运行。0 在常规 16 MB 缓冲区无法创建时结束游戏。 | 未测量。 |
| `VICTORY_FILE_BACKED_PAGES` | 1 = 开启，0 = 关闭 | off（未设置） | *高级。* 用于 Wine 下运行：游戏的物理内存池保存在磁盘文件中，而非页面文件。1 使用 victory.toml 中指定的文件夹，或缓存的 physical-pages 文件夹。 | 未测量。 |
| `VICTORY_HEAP_WINDOWS_USED` | 0 = 关闭 | on（未设置） | *高级。* 仅通过堆读取的游戏内存计为已使用，从而可以分配显卡空间。0 会让这类内存留在 PC 内存中（一份报告中为 1,140 MB）。 | 未测量。 |
| `VICTORY_HOST_TEXTURE_SWEEP` | 0, 1（0 = 关闭） | 1（开启） | *高级。* PC 内存不足时，游戏内存中已不存在的纹理拷贝在 1 到 5 秒后释放，而非保留 10 分钟。0 仅按显存规则保留它们。 | 内存紧张时占用更少内存（一台 64 GB 的 PC 曾保留 5.2 GB 此类拷贝）。 |
| `VICTORY_IDLE_RECLAIM` | 0, 1（0 = 关闭） | 1（开启） | *高级。* 内存吃紧时，释放空闲绘制列表和过大的取数缓冲区。0 保留它们，用于对比运行结果或排查兼容性问题。 | 内存不足时占用更少内存。 |
| `VICTORY_KEEP_FREED` | 0, 1（0 = 关闭） | 1（开启） | *高级。* 显存有富余时，程序释放的显存保留一段时间，而不立即归还。着色器略微越界读取时，读到的是无害的残留数据，而非导致显卡崩溃（设备丢失）。0 立即归还。 | 显存与内存占用更多（最高可达显卡预算的 85%；内存空闲 12 GB 时保留五分钟）；避免崩溃。 |
| `VICTORY_LAZY_VIEWS` | 1 = 开启 | off（未设置） | *高级。* 游戏为流式加载映射的内存，直到被访问时才由 Windows 真正映射。这是与 SOFT VIEWS 同一思路的早期实现；一次测试中仅 2 fps。 | 测试运行中更慢（2 fps）。 |
| `VICTORY_LIBRARY_TRIM` | 0, 1（0 = 关闭） | 1（开启） | *高级。* 十秒内没有加载任何着色器后，着色器库文件的页面从游戏内存释放；Windows 将其保留在文件缓存中。0 保留这些页面，直到 Windows 自行回收。 | 内存占用更少（一次运行中该文件曾占用 1.3 GB）。 |
| `VICTORY_LIST_LAZY` | 0, 1（1 = 开启） | off（未设置） | *高级。* 已提交的游戏绘制列表，在游戏重新使用前不保留程序自身的列表结构。游戏保留的列表因此不占用内存。 | 内存占用更少；未测量。 |
| `VICTORY_LIST_POOL_IDLE_S` | 以秒为单位的数值 | victory.exe 中为 30 s（来自 VICTORY_ALLOCATOR_TRIM）；其余情况永不回收 | *高级。* 复用后无人取用的绘制列表经过多少秒后连同内存销毁。负载峰值会留下备用列表。 | 数值越低，内存越早释放。 |
| `VICTORY_LOWSPEC_ADAPTIVE` | 0, 1（1 = 开启） | off（未设置） | *高级。* 面向低内存 PC：内存（空闲不足约 2 GB）或显存（占用超过 80%）紧张时，削减提前创建的备用缓冲区。仅影响未使用的备用缓冲区。 | 紧张时内存与显存占用更少；缓冲区可能改为游戏过程中创建。 |
| `VICTORY_LOWSPEC_SNAPSHOT_MB` | 以 MB 为单位的数值（至多 512） | 未设置（可能保留 512 MB 加一块过大的缓冲区） | *高级。* 面向低内存 PC：两次提交之间，备用快照缓冲区中保留内存的严格上限。 | 内存占用更少；游戏过程中向 Windows 申请内存的次数更多。 |
| `VICTORY_LOW_SPARE_MB` | 以 MB 为单位的数值，0 = 不预留 | 512 MB | *高级。* 从一开始就在 4 GB 以下预留空闲地址空间，供游戏自身早期分配使用。没有预留时，帧生成的库可能先占满该空间，游戏在窗口打开前停止运行。 | 无（仅地址空间，不占内存）。 |
| `VICTORY_MAP_LEAN` | 0 = 关闭 | on（未设置） | *高级。* 游戏更改内存映射时，仅执行实际需要的 Windows 调用。流入模型时会等待这些调用。 | 开启后流式加载更快（Windows 侧 CPU 占用更低）。 |
| `VICTORY_MAP_ONCE` | 1 = 开启 | off（未设置） | *高级。* 游戏一次映射调用的所有地址范围在同一把锁下处理，而非每个范围一把锁。这是对更快方式的试验。 | 未测量。 |
| `VICTORY_MAP_RUNS` | 1 = 开启 | off（未设置） | *高级。* 连续内存页区段通过同一个 Windows 视图呈现，而非每页一个视图，减少 Windows 调用次数。这是一项试验。 | 未测量。 |
| `VICTORY_MAP_THREADS` | 1 到 32 的数值，或 auto | victory.exe 中为 1，其余情况为 8 | *高级。* 并行更改游戏内存映射的线程数。开启 SOFT VIEWS 时（如 victory.exe），无论本项设为多少都只用一个线程。 | 未测量。 |
| `VICTORY_MEMORY_CARD_MB` | 以 MB 为单位的数值 | 4096 MB | *高级。* 光线追踪及其他着色器按地址读取的游戏内存拷贝，可使用的显存上限。开启光线追踪时若显存溢出，可在小显卡上调低本项。 | 调低后显存占用更少；更多数据留在速度较慢的系统内存中。 |
| `VICTORY_NOT_ZEROED` | 0, 1, 2 | 0（所有新内存清零） | *高级。* 在游戏使用前本就会覆盖的位置，跳过清零新显存：1 针对游戏填充的纹理，2 还包括渲染目标与深度缓冲区。绝不可用于着色器自由写入的内存。 | 旨在减少内存分配时的停顿（一次运行的首个世界帧中为 2.4 s）；默认未开启。 |
| `VICTORY_OWNERLESS_VIEWS` | 数值（0 = 全部保留） | 1048576 | *高级。* 保留多少条无底层资源的纹理视图记录。若永久保留，70 分钟后曾涨到 16.7 GB 内存，帧率减半。 | 0 会使长时间会话中内存无限增长，拖慢游戏。 |
| `VICTORY_PLACED_NORMAL` | 0, 1（0 = 关闭） | 1（开启） | *高级。* 清除游戏在视图描述中残留的字节，避免同一视图被反复记录。关闭时长时间游戏会泄漏数 GB 内存，帧时间翻倍（降速、画面发白、声音卡顿）。 | 0 在长时间会话中泄漏内存并拖慢游戏。 |
| `VICTORY_POOL_FULLEST` | 0, 1（0 = 关闭） | 1（开启） | *高级。* 新纹理放入尚有空间且占用最满的内存块，使稀疏块清空并归还。0 按旧做法使用第一块有空间的块。 | 显存占用更少：此前各块占用 9.3 GB，空余最多 1.9 GB。 |
| `VICTORY_PRELUDE_POOL` | 0, 1（0 = 关闭） | 1（开启） | *高级。* 绘制列表运行前的小型准备列表从池中共享，用完归还，而非各自永久保留（一次 25 分钟运行中有 1,100 个存活，每个约占 2.9 MB 驱动内存）。 | 内存占用更少。 |
| `VICTORY_REMAP_SAME` | 0 = 关闭 | on（未设置） | *高级。* 已在正确地址显示正确页面的内存映射保持不动，不再重新创建。 | 开启节省 CPU；未测量。 |
| `VICTORY_RESIDENCY_HIGH` | 1 = 开启 | off（未设置） | *高级。* 显存耗尽时，每帧使用的显卡内存（缓冲区、渲染目标、深度）获得最高驻留优先级，普通纹理先被移到 PC 内存。在 8 GB 显卡上实测差于 VICTORY_RESIDENCY_PRIORITY。 | 未测出收益；部分运行中帧速跌至慢 40%。 |
| `VICTORY_RESIDENCY_PRIORITY` | 1 = 开启 | off（未设置） | *高级。* 显卡显存耗尽时，Windows 先把纹理移到 PC 内存，再移动渲染目标及其他每帧写入的内存。在内存充足的 8 GB 显卡上帮助很大；测试者在一台 16 GB 内存的笔记本上开启后遇到崩溃（设备被移除）。 | 8 GB 显卡超出显存预算时更快（一次测试中 3.4 到 14.9 fps）；内存较少时有风险。 |
| `VICTORY_RESIDENT_LATER` | 1 = 开启 | off（未设置） | *高级。* 新的显卡内存在后台准备好，临近使用时才等待，而非在创建处立即等待。 | 未测量。 |
| `VICTORY_ROOM_REAL` | 0 = 关闭 | on（未设置） | *高级。* 判断新纹理是否有空间时，检查显卡真实内存占用，避免在显卡已达预算时把纹理块中的空闲间隙算作可用空间。0 回到旧的计数方式，可能导致显卡占满并把内存挤到 PC 内存中。 | 接近显存上限时崩溃与卡顿更少；纹理可能延后加载。 |
| `VICTORY_SAMPLED_EVICT` | 1 = 开启 | victory.exe 中为 0（关闭），其余情况 off | *高级。* 释放一段时间内没有任何着色器读取的纹理以腾出显存。victory.exe 中关闭，因为被释放的纹理在植被上会闪烁。 | 显存占用更少；可能引起闪烁。 |
| `VICTORY_SAMPLED_MARKS` | 1 = 开启 | victory.exe 中为 1（开启），其余情况为 0 | *高级。* 着色器标记其实际读取的纹理槽，以便释放无人使用的纹理腾出显存。修改本项会使着色器重新构建，在重建完成前预计会有卡顿。 | 与其他内存设置共同节省显存；未单独测量。 |
| `VICTORY_SECTION_WINDOW` | 0 = 关闭 | on（未设置） | *高级。* 已加载的游戏数据通过一个长期存在的窗口写入内存，而非每次写入都新建 Windows 视图。 | 开启后加载更快（等待 Windows 锁的时间更少）。 |
| `VICTORY_SLOT_EVICT` | 1 = 开启 | victory.exe 中为 1（开启），其余情况 off | *高级。* 显存不足时，即使纹理槽仍显示某纹理，也释放空闲纹理，直到使用量回落到更低阈值以下。这是防止 8 GB 显卡占满的内存设置之一。 | 显存占用更少。 |
| `VICTORY_SLOT_EVICT_ASIDE` | 0 = 关闭 | on（未设置） | *高级。* 查找待释放纹理的工作在独立线程上运行，而非提交线程。大场景中，它曾在提交线程上每秒占用至多 104 ms。 | 更快（主线程 CPU 占用更低）。 |
| `VICTORY_SLOT_EVICT_KEPT` | 0 = 关闭 | on（未设置） | *高级。* 纹理回收按纹理队列相同的方式，把为缓冲区拷贝和渲染目标保留的内存计入占用。关闭后，8 GB 显卡上纹理可能一直等待并闪烁黑屏。 | 小显卡上发黑的纹理更少。 |
| `VICTORY_SLOT_EVICT_LOW_PERCENT` | 百分比（40 到起始阈值减 1） | 起始阈值减 10（75%） | *高级。* 配合 VICTORY_SLOT_EVICT：持续回收，直到显存占用低于预算的该百分比。 | 数值越低，释放的显存越多；纹理重新加载可能更频繁。 |
| `VICTORY_SLOT_EVICT_MB` | 以 MB 为单位的数值（16 到 2048） | 256 MB | *高级。* 配合 VICTORY_SLOT_EVICT：单次清扫释放的纹理内存上限。 | 数值越高，显存释放越快；重新加载越多。 |
| `VICTORY_SLOT_EVICT_PERCENT` | 百分比（50 到 97） | 85% | *高级。* 配合 VICTORY_SLOT_EVICT：显存占用超过预算的该百分比时开始回收。 | 数值越低，保留的空闲显存越多；纹理重新加载可能更频繁。 |
| `VICTORY_SOFT_VIEWS` | copies、pool、1（两者）、0 = 关闭 | victory.exe 中为 copies（开启），其余情况 off | *高级。* 游戏在两个地址映射的内存，以拷贝形式保存在自身记录中，而非作为 Windows 视图。Windows 视图曾使游戏在过场动画切换时冻结。pool 和 1 还会对游戏自身的映射调用采用相同方式。F1 中也可设置：MEMORY > SOFT VIEWS (NO CUT FREEZES)。 | ON 避免冻结，内存占用略多。 |
| `VICTORY_SPARE_BLOCKS` | 块数（2 到 64） | 64 | *高级。* 显卡尚有空间时，保留多少个空闲的 64 MB 纹理块供复用。64 个块即 4 GB，计入 PC 的内存提交。 | 数值越低内存占用越少；可能产生更多分配。 |
| `VICTORY_SPARE_SCALE` | 1 = 开启 | off（未设置） | *高级。* 按显卡内存预算限制保留的空闲纹理块数量。 | 小显卡上保留的内存更少；未测量。 |
| `VICTORY_SWEEP` | 0 = 关闭 | on（未设置） | *高级。* 每秒释放不再被使用的拷贝、暂存缓冲区和纹理拷贝。0 全部保留。 | 0 的内存占用明显更多。 |
| `VICTORY_SWEEP_AHEAD` | 1 = 开启 | off（未设置） | *高级。* 内存清扫在显卡任务尚未完成时即运行，而非先等到显卡空闲。 | 减少清扫等待导致的卡顿；未测量。 |
| `VICTORY_SWEEP_EVERY_MS` | 以毫秒为单位的数值 | 15000 ms | *高级。* 内存不紧张时，等待显卡的清扫运行频率（紧张时每 1.5 s 一次）。每次这类清扫都会造成一帧卡顿；旧值为 1500。 | 数值越高，卡顿越少。 |
| `VICTORY_SWEEP_PRESS_BY_ROOM` | 0 = 关闭 | on（未设置） | *高级。* 清扫判定内存紧张的依据，除显卡原始占用外，还包括纹理因空间不足而被扣留的情况。关闭后，过场动画中纹理最长可能等待 32 s。 | 显存占满时纹理更早到位。 |
| `VICTORY_TEXTURE_KEEP` | 0, 1（旧规则） | on（未设置：保留至多 10 分钟） | *高级。* 显卡尚有空间时，空闲纹理拷贝保留至多十分钟，而非数秒。0 或 1 回到旧规则，更早释放空闲纹理，导致需要重新上传。 | 有空间时显存占用更多；重复上传更少。 |
| `VICTORY_TEXTURE_KEEP_FREE_MB` | 以 MB 为单位的数值（0 到 8192） | 512 MB | *高级。* 纹理首次上传时，在显卡内存预算中留出的空闲量。一次运行中 8 GB 显卡占满预算后，驱动拒绝执行工作并结束游戏。空闲空间过多会使清扫释放场景正在使用的纹理。 | 数值越高小显卡越安全；纹理重新加载可能更频繁。 |
| `VICTORY_TEXTURE_ROOM_PERCENT` | 百分比，50 到 97 | 未设置：显存预算减去 768 MB 或 5%（至少为预算的 90%）；帧生成开启时为 80，就绪时为 86 | *高级。* Windows 分配给游戏的显存有多少可用于填充纹理。调低可为帧生成、渲染目标和其他程序留出更多空间，但纹理可能延后加载。 | 调低后显存占用更少；纹理模糊状态可能持续更久。 |
| `VICTORY_TEXTURE_SOFT_MB` | 以 MB 为单位的数值（0 = 不限制） | victory.exe 中为 3000 MB，其余情况不限制 | *高级。* 纹理内存超过该数值后，释放闲置纹理使其回落到该水平。与 VICTORY_TEXTURE_BUDGET_MB 不同，它从不拒绝新纹理。 | 控制纹理内存规模；纹理重新加载可能更频繁。 |
| `VICTORY_TEXTURE_SWEEP` | 0 = 关闭，whole | on（未设置） | *高级。* 释放空闲纹理拷贝，使其内存可复用。0 全部保留；whole 每次清扫检查全部纹理，而非一部分。 | 0 显存占用明显更多；whole 的 CPU 占用更高。 |
| `VICTORY_TITLE_SPARE_MB` | 以 MB 为单位的数值，0 = 不预留 | 8192 MB | *高级。* 从一开始为游戏 6.5 GB 内存堆预留的空闲地址空间。部分 PC 上该空间先被其他程序占用，导致游戏崩溃。 | 无（仅地址空间，不占内存）。 |
| `VICTORY_UPLOAD_SPACE` | 0 = 关闭 | on（未设置） | *高级。* 启动时首先为上传内存预留地址空间。没有预留时，空间可能占满，游戏在首个光线追踪帧以“Failed to allocate upload buffer”结束。 | 无特别代价；0 有该崩溃风险。 |
| `VICTORY_WAIT_RESIDENT` | 0、textures | on（未设置） | *高级。* 新显卡内存准备就绪并等待完成后，其他内容才可使用。textures：仅等待纹理内存（缓冲区等待占了等待时间的大部分）。0：不等待；曾导致设备丢失（崩溃）。 | textures 等待更少（一块 RTX 3080 全部合计等待 60 s）；0 有崩溃风险。 |
| `VICTORY_WATCH_LARGE_XMEM` | 0 = 关闭 | on（未设置） | *高级。* 游戏从堆中取用的大块内存被预留，使 Windows 能报告哪些页面被写入，图形侧据此确定拷贝内容。0 将其保留在普通堆上。 | 未测量。 |
| `VICTORY_WINDOWS_BAR_MB` | 以 MB 为单位的数值（0 = 关闭） | 共享内存较小或显卡为 14 GB 及以上时为 4096 MB；内存不足 24 GB 时为 3072 MB；其余为 0 | *高级。* 游戏内存窗口中有多少放入显卡内存，供 CPU 通过总线写入（resizable BAR），而非与显卡共享的 PC 内存。它降低了共享内存占用，并避免一台 16 GB PC 上的显存不足崩溃。 | 一次抓帧中显卡每帧 26 ms（此前 29 ms）；占用显存。 |
| `VICTORY_XMEM_OWN_SEARCH` | 0 = 关闭 | on（未设置） | *高级。* 游戏的大块内存分配由自身的快速空闲空间搜索完成，而非交给 Windows 搜索。Windows 搜索曾持有锁 27 s，导致整台 PC 冻结。 | 开启避免启动时长时间冻结。 |

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_FRAMEGEN_ROOM_RESERVE` | 1 = 开启 | 帧生成开启或就绪时由 victory.exe 设置；其余情况 off | victory.exe 在帧生成时设置的内部标记：为帧生成预留的显存被保留；若最终确认无可用帧生成，纹理上限被限制在 80%。自行设置 VICTORY_TEXTURE_ROOM_PERCENT 会移除该标记。 |
| `VICTORY_RT_HEAP_MB` | 以 MB 为单位的数值，大于 2199、至多 24576 | 游戏自身的 2199 MB | 仅 Series X：扩大游戏的渲染目标内存，使全尺寸 3840x2160 场景能够容纳（否则会在显存不足检查处停止）。8000 在 RTX 5090 上可运行；12000 会导致游戏异常。仅适用于已知零售版本。 |
| `VICTORY_SCENE_POOL_MB` | 以 MB 为单位的数值，大于 710、小于 4096 | 游戏自身的 710 MB | 仅 Series X：扩大游戏的场景内存池；配合 VICTORY_RT_HEAP_MB 才能容纳全尺寸 3840x2160 场景。仅适用于已知零售版本。 |

</details>

<details><summary><b>Shaders and pipelines</b>（着色器与管线，112 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_CLEAR_SHADERS` | 1 = 本次启动时清除 | off（未设置） | 游戏启动前删除已转换的着色器和已构建的管线，使其重新生成（设置、存档、日志以及打过补丁的游戏镜像会保留）。更新后画面异常时使用。F1 菜单的重启会设置它；它只在 victory.exe 启动时作为环境变量生效，不能从 victory-settings.txt 读取。F1 中也有：TOOLS > CLEAR SHADER CACHE。 | 重新构建（或预载）着色器期间会卡顿。 |
| `VICTORY_EARLY_ALL` | 1 = on | off（未设置） | 游戏创建的每个着色器都会一次性全部构建，无论之前是否被请求过，驱动缓存会保留它们供以后运行使用。 | 启动更慢；后续运行着色器卡顿更少。 |
| `VICTORY_PRELOAD` | 1 = 本次启动时预载 | off（未设置）；新 victory.exe 首次启动总会预载 | 游戏启动前构建所有着色器和已知管线，游玩过程中卡顿大幅减少；这可能耗时较长。F1 菜单的重启会设置它；它只在 victory.exe 启动时作为环境变量生效（也可用 `victory play --preload`）。F1 中也有：TOOLS > PRELOAD SHADERS。 | 之后卡顿更少；首次需要长时间等待。 |
| `VICTORY_PRELOAD_JOBS` | 线程数 | 未设置：转换用全部 CPU 线程，构建管线约用其中三分之二 | 着色器预载同时使用多少线程（以及管线构建进程）。如果预载导致 PC 内存耗尽或无法正常使用，就调低它。 | 线程越多预载完成越快，但占用更多内存和 CPU。 |
| `VICTORY_AMBIENT_ASIDE` | 1 = on | off（未设置） | *高级。* 光照估算的着色器在独立线程上构建，在它们就绪前先略去该估算。用于着色器缓存为空的首次启动：当时构建这些着色器会把游戏卡住足够久，触发其 30 秒看门狗。 | 未测量。 |
| `VICTORY_CHARACTER_WAIT` | 1 = on | off（未设置） | *高级。* 角色的绘制会像全屏通道那样等待其着色器构建完成，而不是在帧的时间耗尽后被跳过。着色器缓存为空时，角色身体可能有数秒缺失。 | 着色器构建期间帧可能被卡更久。 |
| `VICTORY_CLAMP_EARLY` | 1 = on | off（未设置） | *高级。* 程序为游戏间接绘制准备的两个小型着色器在启动时、着色器工作线程开始之前就构建好，这样在着色器缓存为空时，稍后构建它们也不会把游戏卡住超过其 30 秒看门狗。 | 未测量。 |
| `VICTORY_CODE_TABLE_AFTER` | 1 = on | off（未设置） | *高级。* 决定转换后着色器的常量表从何处开始。默认关闭：开启曾是默认值时，RTX 3080 Ti 每帧显卡耗时从 18-19 ms 涨到 76-224 ms。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 部分显卡上更慢（见上）。 |
| `VICTORY_COMPILE_MEMORY` | 0 = off | on（未设置） | *高级。* 驱动着色器编译只在剩余内存足够时启动（先估算，随后逐步学习）；可用内存偏低时逐个进行。victory.exe 保持开启：若不开启，预热阶段的 8 个编译进程会在 16 GB 内存的 PC 上同时运行。 | 0 的提升只在误差范围内（16.2 对比 15.7 fps），且有内存崩溃风险。 |
| `VICTORY_COMPUTE_AHEAD` | 一个数字 | 无限制（未设置） | *高级。* 配合 VICTORY_COMPUTE_FIRST：只有在正在构建的计算着色器少于该数量时，它们才会插队提前。 | 未测量。 |
| `VICTORY_COMPUTE_FIRST` | 1 = on | off（未设置） | *高级。* 游戏正在等待的计算着色器先于图形着色器构建，快的优先；耗时很长的光线追踪着色器保持原有顺序。用于着色器缓存为空、场景在缓慢构建之后黑屏数分钟的情况。 | 未测量。 |
| `VICTORY_COMPUTE_KEEP` | 工作线程数；0 = 关闭 | 0（关闭） | *高级。* 尚无任何请求的计算着色器最多只能占用除该数量之外的全部着色器工作线程，保证游戏正在等待的着色器能找到空闲工作线程。 | 未测量。 |
| `VICTORY_D3D12_BACKGROUND` | 0 = off | on（未设置：由 Windows 决定） | *高级。* 0 关闭驱动在着色器生成后数分钟内再次编译它们的后台工作。实验项：这些线程停止后帧更快，但随后保留的着色器是否会让显卡变慢尚不清楚。 | 除一次测试外未测量。 |
| `VICTORY_DESERIALIZE_COMPUTE` | 1 = on | off（未设置） | *高级。* 加载主机保存的计算着色器，而非由游戏自行构建。关闭时加载的许多着色器来自无法转换的主机代码，界面背后场景一直呈灰色。 | 未测量。 |
| `VICTORY_DXC` | 文件或文件夹路径 | 先在 dxil.dll 旁边，然后是程序目录，最后是 System32 | *高级。* 从何处加载 dxcompiler.dll，用于编译程序自带的辅助着色器。 | 无。 |
| `VICTORY_EARLY_DEPTH` | 1 = on | victory.exe 中为 1（on），其余为 off | *高级。* 像主机那样，被其他物体遮挡的像素在上色前就被剔除。它还能修复头发后方玻璃被头发替代显示的问题。更改后着色器会重新转换。F1 中也有：ADVANCED > EARLY DEPTH TEST。 | 开启时更快；关闭仅用于测试。更改后重建着色器期间会卡顿。 |
| `VICTORY_F16_NEAREST` | 1 = on | off（未设置） | *高级。* 像主机那样对着色器中的 16 位浮点结果取整，而不是按 PC 显卡的方式（NVIDIA 上低一档）。结果精确，但未在实际游玩中验证，且会给每一次此类运算增加开销。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | GPU 开销略增；未测量。 |
| `VICTORY_FILTER_3D` | 1 = on | off（未设置） | *高级。* 调色查找（3D 纹理）在着色器中完成过滤，而不是由显卡过滤。用于调色结果出现色带并带绿色、品红色边缘的运行情况，属实验项。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_FIRSTLANE_OWN` | 1 = on | off（未设置） | *高级。* 一条捷径，放行部分被转换器拒绝的着色器，使其从主机 64 宽线程组自身这一半读取数值。仅在部分情况下精确。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_FIRST_HALF` | 0 = off | on（未设置） | *高级。* 允许读取半成品插值数值的着色器（例如部分延迟光照）在第二次尝试时转换成功，而不是被丢弃。0 拒绝它们。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_GROUP_SYNC` | 2, 1, 0 | 2（每个屏障都等待） | *高级。* 决定哪些着色器屏障会等待整组线程。1 只在所有线程都到达时等待；0 从不等待（结果错误；仅用于测试屏障是否会让显卡挂起）。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 数值较低仅用于测试；0 会破坏画面。 |
| `VICTORY_HELD_FRAME_MS` | 毫秒数 | 每个绘制都等待其着色器时为 20000 ms（默认）；否则关闭 | *高级。* 在停止等待着色器之前，游戏可以多久不显示一帧，避免冷着色器缓存触发游戏的 30 秒看门狗。 | 未测量。 |
| `VICTORY_HELPER_OWN` | 0 = off | on（未设置） | *高级。* 决定着色器边缘像素如何读取共享数值的细节；开启时与主机更一致。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 无。 |
| `VICTORY_HOLD_DROPPED` | 0, 1（1 = on） | off（未设置） | *高级。* 当绘制因着色器尚未构建而被跳过时，屏幕保留上一完整帧，而不显示不完整的帧（最长保持 VICTORY_HOLD_DROPPED_MS）。若着色器仍在构建时看到黑屏或半绘制帧，此选项有用。 | 未测量。 |
| `VICTORY_HOLD_DROPPED_MS` | 毫秒数 | 2000 ms（仅在 VICTORY_HOLD_DROPPED=1 时生效） | *高级。* 开启 VICTORY_HOLD_DROPPED 时，不完整帧连续被延后的最长时间。超过后就按现有内容显示，直到完整帧到来。 | 无。 |
| `VICTORY_KEEP_OLD_SHADERS` | 1 = on | off（未设置） | *高级。* 某次更新改变了着色器的转换方式后，旧着色器缓存通常会在启动时删除（它只占用磁盘空间）。设为 1 则保留，例如用于回退到旧版本构建。 | 无（占用磁盘空间）。 |
| `VICTORY_LDS_BOUNDS` | 0 = off | on（未设置） | *高级。* 像主机那样，丢弃越出着色器自身共享内存的读写。在一次测试中，去掉这些边界限制后帧率减半（RTX 5080）。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 关闭时慢得多。 |
| `VICTORY_LDS_BOUNDS_EXEMPT` | 着色器 ID（16 位十六进制数）、all 或 0 | 面部着色器 | *高级。* 不受共享内存边界约束的着色器。默认是面部着色器：受约束时，过场动画中除眼睛和牙齿外的面部都无法绘制。all 豁免全部；0 不豁免任何着色器。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | all 时帧率约为一半。 |
| `VICTORY_LDS_INIT_HOIST` | 0 = off | on（未设置） | *高级。* 共享计数器的初始值也存储在着色器开头，这一步能让更多着色器精确转换。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_LDS_LAST_RESORT` | 1 = 全部、着色器 ID、0 = 无 | 仅光线追踪结构构建器的着色器 | *高级。* 其他方式都行不通时，启用兜底转换的着色器。默认值保证光线追踪正常工作。1（每个被拒绝的着色器）损失 3.6 fps，并在窗口反射中留下杂色。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 1 更慢（一次测试中损失 3.6 fps）。 |
| `VICTORY_LDS_LOOP_ATOMICS` | 0 = off | on（未设置） | *高级。* 循环内更新的共享计数器，无需让主机线程组的两半相互等待。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 开启更快；未测量。 |
| `VICTORY_LDS_MESH_FREE` | 1 = on | off（未设置） | *高级。* 网格着色器不受共享内存边界约束。受约束时，部分角色可能保持默认姿势（双臂张开）。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_LDS_WRITE_ONLY_OK` | 1 = on | off（未设置） | *高级。* 为仅在部分位置写共享内存的着色器恢复一条较早的捷径。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_LIBRARY_HANDLE` | 0, 1（0 = off） | 1（on） | *高级。* 着色器库文件在使用期间保持打开。否则在同一次运行中保存库可能损坏从中加载的内容（页被读成全零）。0 像以前那样关闭它。 | 无。 |
| `VICTORY_LIBRARY_KEEP_MB` | MB 数（0 = 从不） | 1024 MB | *高级。* 当磁盘上已保存的着色器库超过该大小时，在一次运行结束时只保留仍在使用的内容重建库。否则旧版本构建的着色器会不断堆积（有一个库达 4.78 GB，其中仅 986 个着色器被使用）。 | 缓存文件更小；磁盘和内存占用更少。 |
| `VICTORY_LIBRARY_LOADS` | 一个数字，或 never | 无限制（未设置） | *高级。* 一次最多从已保存库中加载的着色器数量。never 不从库中加载任何内容，重新构建所有着色器，用于区分是加载慢还是构建慢。 | never 慢得多（所有着色器重新构建）；属测试项。 |
| `VICTORY_LIBRARY_LOAD_HOLD` | 0, 1（1 = on） | off（未设置） | *高级。* 库正在保存时，着色器加载会等待，而不是与保存并行进行。日志中多数缓慢加载都与保存过程重叠。 | 未测量。 |
| `VICTORY_LIBRARY_LOCK` | 0, 1（1 = on） | off（未设置） | *高级。* 1 像以前那样，同一时间只允许一个着色器库调用运行。关闭时，着色器构建线程并行使用库。 | 1 更慢：构建线程逐个生成着色器。 |
| `VICTORY_LIBRARY_MAP` | 0, 1（0 = off） | 1（on） | *高级。* 已保存的着色器库文件映射到内存，并通过映射保存。0 像以前那样通过普通缓冲区读写。 | 保存时占用内存更少（大型库约少 1.3 GB）。 |
| `VICTORY_LIBRARY_SAVE_AFTER_LOADS` | 0, 1（1 = on） | off（未设置） | *高级。* 在新着色器仍在构建时保存着色器库，会等到没有着色器正在加载的时刻再执行。 | 未测量。 |
| `VICTORY_LIBRARY_SAVE_BUSY_S` | 秒数 | 180 秒 | *高级。* 大量新着色器正在构建时（新区域、过场动画），着色器库保存间隔至少为该秒数。每次保存都会写入整个库，并在运行期间暂缓新着色器。 | 数值越低，突发期间保存次数越多、卡顿越多（一次保存让游戏冻结 15 s）；旧值为 20。 |
| `VICTORY_LIBRARY_SAVE_MADE` | 着色器数量（0 = 关闭） | 0（关闭） | *高级。* 在着色器缓存几乎为空时（启动时低于 64 MB），突发期间新增着色器达到该数量后也保存一次库，避免早期崩溃丢失全部着色器。 | 未测量。 |
| `VICTORY_LIBRARY_SAVE_QUIET` | 毫秒数 | 0（关闭） | *高级。* 着色器库的定时保存会等到连续这么长时间没有着色器加载才执行。退出时的保存不等待。 | 未测量。 |
| `VICTORY_LIBRARY_SAVE_S` | 秒数 | 按大小：256 MB 以内为 20 s，更大的库间隔更长（4.78 GB 时为 6 分钟） | *高级。* 游玩期间，着色器库一次保存后到再次保存前的等待时长。给定固定数字则覆盖按大小的规则。 | 数值越低，游玩期间写入磁盘越多（大型库每 20 s 重写 4.78 GB）。 |
| `VICTORY_LIBRARY_SAVE_TIMER_S` | 秒数（5 到 3600） | off（未设置） | *高级。* 还会在独立线程上每隔这么多秒保存一次着色器库，避免游戏非正常退出时丢失突发期最后的着色器。 | 未测量。 |
| `VICTORY_LIBRARY_SHARDS` | 2 到 16 之间的数字 | 1（关闭） | *高级。* 将着色器加载分散到库的多个只读副本上，避免全部等待同一个副本。针对加载缓慢的测试项。 | 未单独测量；旨在减少长时间加载等待。 |
| `VICTORY_LIBRARY_STATIC_SAMPLERS` | 0, 1 | 未设置（只有纹理过滤位置固定的着色器使用库） | *高级。* 哪些带内置纹理采样器的着色器可以从已保存库加载。若错误加载，NVIDIA 驱动会用错过滤器：光照出现色阶并带绿色、品红色边缘。1 全部存储（旧方式）；0 一个都不存储。 | 0 每次启动重建更多着色器；未测量。 |
| `VICTORY_LIBRARY_STORE_LATER` | 0, 1（0 = off） | 1（on） | *高级。* 库保存期间构建出的着色器立即使用，保存完成后再存入库。0 像以前那样让它等待保存结束。 | 更快：保存期间停顿更少（大型保存耗时数秒）。 |
| `VICTORY_LOOPS_WAVE` | 1（默认）、2、0 | 1：主机 64 宽计算着色器 | *高级。* 决定哪些计算着色器的循环由拆分后的主机线程组两半共同保留。2 对所有计算着色器执行，0 一个都不执行（水面面片可能缺失）。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_MADE_ASIDE` | 0, 1（1 = on） | off（未设置） | *高级。* 部分辅助 GPU 程序在首次使用时于独立线程上生成，使发起请求的线程不会在驱动中等待。曾有一次运行因等待被游戏看门狗终止。 | 未测量。 |
| `VICTORY_MED3_CLAMP` | 0, 1（0 = off） | 1（on） | *高级。* 转换着色器时，两个操作数为固定数字的“三值取中”写法改写为简单钳制。结果完全相同。更改后所有着色器都会重新转换。 | 着色器开销略降（GPU）；未测量。更改后会重建着色器缓存。 |
| `VICTORY_MEMORY_FLOOR_MB` | MB 数（0 = 关闭） | 1024 MB | *高级。* PC 可用内存低于该数值时，图形驱动逐个构建着色器。驱动着色器编译器可能占用数 GB 内存，内存耗尽会终止游戏。 | 内存偏低时着色器构建更慢；避免内存不足崩溃。 |
| `VICTORY_MESH_LINK` | 1 = on | off（未设置） | *高级。* 将输出超出显卡容量的网格着色器与其下游像素着色器关联起来。属实验项。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_MESH_OUTPUT_STRICT` | 1 = on | off（未设置） | *高级。* 拒绝输出超过显卡 32 KB 限制的网格着色器，而不是照常发送。用于测试某个着色器是否会让显卡挂起。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量：属测试项。 |
| `VICTORY_MINMAX_NONZERO` | 0, 1（0 = off） | 1（on） | *高级。* 转换着色器时，当 max 或 min 一侧为非零固定数字，省去对两个零的判断。结果完全相同。更改后所有着色器都会重新转换。 | 着色器开销略降（GPU）；未测量。更改后会重建着色器缓存。 |
| `VICTORY_PIPELINE_ASKED_WORKERS` | 0 到 8 之间的数字 | 0 | *高级。* 额外的着色器构建线程，只构建某个绘制正在等待的着色器（全屏通道优先）。曾有一个通道被缓慢着色器占住所有构建线程，等待超过 3 分钟。 | 新缓存下缺失着色器的长时间等待更少；占用更多 CPU。 |
| `VICTORY_PIPELINE_BOOK` | 0, 1（1 = on） | victory.exe 中为 1，其余为 off | *高级。* 记录游戏创建的每一种着色器组合，以便在游玩前全部构建（victory warm）；程序或图形驱动每次变更后执行一次。 | 游玩时无开销；使着色器预载成为可能，从而消除卡顿。 |
| `VICTORY_PIPELINE_BOOST` | 0, 1（0 = off） | 1（on） | *高级。* 正在构建某个绘制等待着色器的构建线程，在该绘制等待期间提升到游戏的优先级。其余情况下构建线程以最低优先级运行。 | 缺失着色器的等待更短。 |
| `VICTORY_PIPELINE_COMPUTE_WAIT` | 0, 1（0 = off） | 1（on） | *高级。* 计算任务等待其着色器构建完成，而不是被跳过。部分任务每个场景只运行一次；若被跳过，画面可能数分钟保持错误（旧房间的画面叠加在屏幕上）。 | 遇到新着色器时有一次性停顿，而不是画面损坏。 |
| `VICTORY_PIPELINE_COMPUTE_WAIT_MS` | 毫秒数 | 3000 ms | *高级。* 一帧等待计算着色器的总时长上限，超过后后续计算任务回退到常规预算。避免首次运行冻结过久被游戏看门狗终止。 | 数值越高，新缓存下允许的停顿越长。 |
| `VICTORY_PIPELINE_FAST_CORES` | CPU 逻辑处理器编号 | off（未设置） | *高级。* 已知构建耗时 10 秒或以上的着色器，从该处理器编号起在快速核心上构建（适用于有快、慢核心的 CPU）。 | 未测量。 |
| `VICTORY_PIPELINE_HITS_FIRST` | 0, 1（1 = on） | off（未设置） | *高级。* 在已知缓慢的着色器中，较快的先构建，使快速的缓存加载不必排在长耗时构建之后。 | 未单独测量；关闭时加载曾排在构建之后等待 12 到 21 s。 |
| `VICTORY_PIPELINE_KEEP_FREE` | 构建线程数 | 0（关闭） | *高级。* 提前构建的着色器最多只能占用除该数量之外的全部构建线程，保证绘制请求的着色器总能找到空闲构建线程。 | 未测量。 |
| `VICTORY_PIPELINE_LOWEST` | 0, 1（0 = off） | 1（on） | *高级。* 着色器构建线程以最低优先级运行，低于游戏所有线程，仅在绘制等待它们期间除外。0 像以前那样以略低于普通的优先级运行。 | 后台构建着色器时游戏更流畅。 |
| `VICTORY_PIPELINE_MOST_DROPPED` | 0, 1（1 = on） | off（未设置） | *高级。* 在被请求的着色器中，因被跳过而影响绘制最多的那个先构建。新缓存下，场景主着色器可能排在数百个其他着色器之后，屏幕一直黑屏。 | 未测量。 |
| `VICTORY_PIPELINE_NOW_FIRST` | 0, 1（1 = on） | off（未设置） | *高级。* 当前帧或上一帧请求的着色器先构建，先于已离开场景的较早请求。 | 未测量。 |
| `VICTORY_PIPELINE_PREFETCH` | 0, 1（0 = off） | 1（on） | *高级。* 早先运行已知的着色器，在游戏创建第一个着色器时就启动构建，先于逐个请求。0 仅在游戏创建它们时启动。 | 加载期间缺失着色器更少。 |
| `VICTORY_PIPELINE_QUICK_FIRST` | 0, 1（1 = on） | off（未设置） | *高级。* 当下一个待构建着色器是计算着色器时，已知最快的计算着色器先构建，使快的不必排在 20 秒或以上的构建之后。 | 未测量。 |
| `VICTORY_PIPELINE_SLOW` | 0, 1 | 未设置（新缓存下启用限制；已有保存库为本次运行服务后解除） | *高级。* 将尚无绘制请求、已知耗时较长的着色器限制在四分之一构建线程内。1 在缓存已预热时也保留限制；0 按游戏创建顺序构建。 | 不加限制时，新缓存下场景最初 90 s 每帧耗时 0.5 到 1.6 s。 |
| `VICTORY_PIPELINE_SLOW_FIRST` | 0, 1（1 = on） | off（未设置） | *高级。* 在缓慢着色器中，耗时最长的先构建，10 s 或以上的以普通优先级构建，避免耗时数分钟的着色器最后才启动。 | 未测量。 |
| `VICTORY_PIPELINE_SLOW_QUIET` | 0、all，或 3/4 这样的分数 | 0（四分之一构建线程） | *高级。* 游戏没有其他请求时，允许多少构建线程构建缓慢着色器。 | 数值越高，空闲时段缓慢着色器完成越快；占用更多 CPU。 |
| `VICTORY_PIPELINE_WAIT_ALL` | 0, 1（0 = off） | 1（on） | *高级。* 每个绘制都等待其着色器构建完成（每帧最长 10 s），而不是半秒后被跳过。被跳过的绘制曾让成片树木消失一秒。0 跳过它们。 | 遇到新着色器时有停顿，而不是物体缺失；预载着色器可同时避免两者。 |
| `VICTORY_PIPELINE_WAIT_FREE` | 0, 1（1 = on） | off（未设置） | *高级。* 绘制只等待当前有构建线程可处理的着色器；若所有构建线程都忙，其绘制立即被跳过。全屏通道仍会等待。 | 新缓存下长帧更少（一例中关闭时为 2 到 3 fps），但缺失物体更多。 |
| `VICTORY_PIPELINE_WAIT_MS` | 毫秒数 | 500 ms | *高级。* 在跳过绘制之前，一帧跨所有线程等待尚未构建着色器的总时长上限。 | 数值越高，停顿越长，缺失物体越少。 |
| `VICTORY_PIPELINE_WAIT_SHARED` | 0, 1（0 = off） | 1（on） | *高级。* 一帧的着色器等待预算由所有线程共享。0 为每个线程单独分配，曾导致五个线程在一帧中各等待 2.5 s。 | 更快：着色器构建期间停顿更短。 |
| `VICTORY_PIPELINE_WORKERS` | 1 到 64 之间的数字 | CPU 线程数的四分之三，2 到 24（内存较小的 PC 最多 8） | *高级。* 构建着色器的线程数量。这些线程运行优先级低于游戏自身线程。 | 线程越多，新缓存构建越快，但占用更多 CPU 和内存。 |
| `VICTORY_PRELOAD_USED_MIN` | 管线数量 | 1000 | *高级。* 当早先运行使用的管线列表至少达到该数量时，预载只构建这些管线；列表较短（运行在菜单处结束或崩溃）则改为构建所有已知管线。 | 游戏内无开销；影响预载耗时。 |
| `VICTORY_QUAD_DIVERGENT` | 0 = off | on（未设置） | *高级。* 允许在分支内比较相邻像素的着色器转换。0 拒绝它们，导致每个带此类着色器的绘制都被丢弃：约占游戏着色器的四分之一。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 无；0 会破坏画面。 |
| `VICTORY_RAW_HIGH` | 1 = on | off（未设置） | *高级。* 允许部分内存地址无法完全追踪的计算着色器转换，而不是拒绝。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_RAW_VIEWS` | 0, 1（0 = off） | 1（on） | *高级。* 保留每个缓冲区视图的原始副本，供按计算出的编号选择缓冲区的着色器使用。需要支持超大视图表的显卡。0 让此类着色器像以前那样直接读取游戏的视图。 | 未测量。 |
| `VICTORY_RAW_VIEW_CLAMP` | 0, 1（0 = off） | 1（on） | *高级。* 原始缓冲区视图裁剪到其背后缓冲区的大小。0 不做检查，直接使用游戏请求的大小。 | 未测量。 |
| `VICTORY_RDNA_FLOAT` | 一个数字（位掩码），0 = 无 | all | *高级。* 仅在 AMD Radeon 显卡上：部分主机浮点运算改写为显卡自身的单条指令。对 NVIDIA 显卡无效。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | NVIDIA 上无影响；RX 7900 XTX 上更快（18.4 降到 17.6 ms）。 |
| `VICTORY_ROOT_CACHE` | 0 = off | on（未设置） | *高级。* 布局相同的管线共享同一个已编译布局对象，而非各自创建。 | 管线创建更快，内存占用更少。 |
| `VICTORY_SAFE_SINGLE_WAVE` | 0 = off | on（未设置） | *高级。* 部分 64 线程计算着色器采用精确转换，而非会破坏求和与共享结果的近似转换。0 是植被闪烁期间的测试项。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_SAMPLER_ORDER` | 0 = off | on（未设置） | *高级。* 每次运行都按相同顺序把纹理采样器交给驱动，使驱动自身的着色器缓存能重新命中管线。0 按随机顺序生成，导致每次启动都重建管线。 | 启动更快、卡顿更少；0 会带来着色器重建。 |
| `VICTORY_SCREEN_EARLY` | 1 = on | off（未设置） | *高级。* 全屏通道在游戏创建时即排入构建队列，而不是等到首次绘制，避免排在数千个其他着色器之后。可避免长时间着色器构建期间游戏被其 30 秒看门狗关闭。 | 着色器缓存为空时长时间等待更少。 |
| `VICTORY_SCREEN_WAIT_MS` | 毫秒数（0 = 与其他通道相同） | 10000 ms | *高级。* 覆盖整屏的绘制等待其着色器构建完成的时长上限，超时则该帧跳过。控制在游戏 30 秒看门狗以内。 | 数值越低，长时间停顿越少，但着色器构建期间跳过的绘制越多。 |
| `VICTORY_SCREEN_WAIT_ONCE` | 1 = on | off（未设置） | *高级。* 等待超时过一次的全屏通道不再等待，其绘制在着色器构建完成前一直跳过。一次运行中，此类第二次等待大多仍然超时。 | 着色器缓存为空时加载停顿更短。 |
| `VICTORY_SHADER_OPT` | 0 = 无，一个数字（位掩码） | 447（除一项外的全部清理步骤） | *高级。* 对每个转换后的着色器执行哪些清理步骤。所有步骤结果均精确；0 或更少步骤用于区分是转换错误还是清理错误。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 0 使着色器变慢；未测量。 |
| `VICTORY_STRICT_JOINS` | 1 = on | off（未设置） | *高级。* 拒绝那些把转换器无法表达的数值悄悄当作零处理的着色器。随后约 40 个着色器（载具车漆、植被）停止绘制；用于统计它们的数量。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量：属测试项。 |
| `VICTORY_THREAD_TICKET` | 0 = off | on（未设置） | *高级。* 主机线程组跨显卡多个线程组的着色器，从共享计数器获取线程编号。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_TRANSLATE_JOBS` | 一个数字，或 auto | 无限制（未设置） | *高级。* 后台构建线程同时转换的着色器数量。auto：处理器数量减 14（主机线程数），至少为 1。游戏自身线程绝不会被挤占。 | 数值越低，着色器构建期间留给游戏的 CPU 越多；构建完成越晚。 |
| `VICTORY_UNIFORM_LOADS` | 1 = on | off（未设置） | *高级。* 将每个线程都相同执行的部分内存读取视为共享，省去主机线程组两半之间的一次等待。未在实际游玩中验证。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_VMEM_ALIGN4` | 0 = off | on（未设置） | *高级。* 像主机那样，着色器缓冲区读写的地址向下对齐到 4 字节。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 无。 |
| `VICTORY_WARMUP_RESTART` | 秒数 | 未设置（改为首次启动预载着色器） | *高级。* 新 victory.exe 首次启动时：不在游戏启动前预载所有着色器，而是在场景开始绘制后运行这么多秒，然后重启。 | 游玩中构建的着色器会在预热期间造成卡顿。 |
| `VICTORY_WARM_BAD` | 0 = 重试 | 未设置：跳过此前导致工作线程崩溃的管线 | *高级。* 跳过早先预载中导致构建进程崩溃的管线；0 重试它们（如同 `victory warm --again`）。 | 游戏内无开销；可能延长预载时间。 |
| `VICTORY_WAVE_DEEP_SKIPS` | 0 = off | on（未设置） | *高级。* 转换器在采用近似方式之前，为适配主机 64 宽线程组所写着色器尝试的方式之一。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_WAVE_FOLDED` | 1 = 优先，0 = 从不 | 作为兜底手段（未设置） | *高级。* 对 64 宽着色器，在每个显卡线程中运行两个主机线程。默认仅在其他所有精确方式失败后使用；1 优先尝试；0 从不使用。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_WAVE_FOLDED_SKIP` | 着色器名的逗号分隔列表（空 = 无） | lightAtlas（未设置） | *高级。* 名称包含其中任一文本的着色器不进行折叠。默认跳过粒子光照图集；折叠时室内每帧显卡耗时 13 到 124 ms。 | 默认值更快。 |
| `VICTORY_WAVE_LOCAL` | 0 = 关闭，idiom | on（未设置） | *高级。* 作为兜底手段，让主机 64 宽线程组的两半各自独立工作。这对部分着色器精确、对其余为近似；idiom 仅允许精确的那些。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_WAVE_OWN_BITS` | 0 = off | on（未设置） | *高级。* 让游戏的光照循环无需主机线程组两半交换数值即可精确转换。0 像以前那样拒绝它们。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_WAVE_PAIR` | 0 = off | on（未设置） | *高级。* 主机 64 宽线程组的两半在着色器需要时汇合交换数值。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_WAVE_PAIR_NOT` | 着色器 ID（十六进制），逗号分隔 | none（未设置） | *高级。* 不采用 WAVE_PAIR 形式的着色器，用于两半仍会失步的着色器。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_WAVE_WIDE` | 1 = 全部，0 = 从不 | 仅列出的着色器，且作为回退手段（未设置） | *高级。* 宽幅转换，将组屏障置于分支和循环内部。1 对每个拆分着色器使用（测试中曾导致显卡失效）；0 从不使用。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 1 可能导致显卡崩溃。 |
| `VICTORY_WAVE_WIDE_FALLBACK` | 0 = off | on（未设置） | *高级。* 原本会被丢弃的着色器先尝试宽幅转换。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |
| `VICTORY_WAVE_WIDE_FALLBACK_SKIP` | 着色器 ID 前缀，逗号分隔；空 = 无 | 反射着色器 | *高级。* 从不采用宽幅回退的着色器。默认是反射着色器：采用后它们会在光滑表面上留下杂色（绿色地板、窗户中的闪光）。更改后着色器会重新构建，在重建完成前预计会有卡顿。 | 未测量。 |

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_DEFRAG` | 0 = off | on（未设置） | 0 排除游戏的内存整理计算着色器（其工作被丢弃），用于与运行该着色器的情况对比。更改后着色器会重新构建，在重建完成前预计会有卡顿。 |
| `VICTORY_DRIVER_CACHE` | 0 = off | on（未设置） | 0：本次运行不使用驱动自身的着色器缓存，着色器完全冷启动构建。用于测试；需要开启 Windows 开发者模式。缓存不会被清除。 |
| `VICTORY_LIBRARY_DIR` | 文件夹路径 | off：缓存的 pipelines 文件夹 | 将已构建管线库文件放在多个缓存文件夹共享的目录中，使每次驱动编译只付出一次（跑分与 A/B 对比运行）。 |
| `VICTORY_LOOSE_COMPUTE` | 0, 1（1 = on） | off（未设置） | 构建游戏从自身缓存部件加载的计算着色器。关闭时，游戏回退到完整着色器，后者转换效果好得多（一次会话中丢弃的绘制为 3%，而非 29%）。 |
| `VICTORY_LOOSE_PIPELINES` | 0, 1（1 = on） | off（未设置） | 游戏请求从自身缓存部件加载计算着色器时，1 尝试用这些部件构建它。关闭时，调用失败，游戏像往常那样使用回退方案。 |
| `VICTORY_WAVE_FOLDED_ONLY` | 着色器名的逗号分隔列表 | off（未设置） | 用于排查哪个着色器负责什么：只有名称包含其中任一文本的着色器，才在 32 通道显卡上进行 64 通道折叠。 |

</details>

<details><summary><b>Textures</b>（纹理，93 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_PAINTED_EVERY` | 帧数（0 到 120，0 = off） | 0 (off) | 隔多久重新检查一次游戏未声明就重绘的纹理（屏幕、动态招牌）。不开的话，这类纹理可能数秒显示旧画面。数值越小，变化反映得越早。另见 F1：LIGHTING > REPAINTED TEXTURES。 | 占用 CPU 时间；每帧都检查代价最高。 |
| `VICTORY_TEXTURE_NO_WAIT` | 1 = on | victory.exe 中为 1 (on)，其余为 off | 仍在载入的纹理用已到达的部分先显示，不让游戏等全部到齐。纹理可能偏模糊，或晚一帧到达。另见 F1：MEMORY > TEXTURE NO WAIT。 | 减少停顿：世界流式载入时曾观察到最长 3.7 s 的等待。 |
| `VICTORY_AHEAD_ADMIT` | 1 = on | off（未设置） | *高级。* 开启纹理提前上传（VICTORY_UPLOAD_AHEAD，victory.exe 中为 on）时，在游戏提交线程大量时间都在等待显卡的情况下，暂缓这些上传：同时在途字节更少，上传任务彼此错开。起因是在 RTX 4070 上独立上传队列拖慢了显卡的主要工作。 | 未测量。 |
| `VICTORY_AHEAD_ADMIT_GAP_MS` | 毫秒数 | 33 ms | *高级。* VICTORY_AHEAD_ADMIT=1 且判定显卡忙碌时，两次纹理提前上传任务之间的最小间隔。 | 未测量。 |
| `VICTORY_AHEAD_ADMIT_MB` | MB 数 | 16 MB | *高级。* VICTORY_AHEAD_ADMIT=1 且判定显卡忙碌时，同时在途的纹理提前上传上限（其余情况为 96 MB）。超出上限的上传并入本帧自身工作完成，等同于不开启提前上传。 | 未测量。 |
| `VICTORY_AHEAD_ADMIT_WAIT_PCT` | 0 到 100（百分比） | 25% | *高级。* VICTORY_AHEAD_ADMIT=1 时：提交线程在最近一秒内必须有多大比例时间在等待显卡，才判定显卡忙碌并启用上传限制。 | 未测量。 |
| `VICTORY_ALIAS_COPY` | 0 = off，1 = 仅单层级纹理 | on（未设置：全部类型） | *高级。* 当游戏把同一块内存用作两张不同纹理时，着色器写入其中一张的内容会复制到另一张，避免被读成黑色（天空光照、光照探针、反弹光）。0 关闭此行为，这些读取结果为黑色；1 只作用于单层级、单图层的纹理，与最初实现一致。 | 未测量。 |
| `VICTORY_ALIAS_DIRECT` | 1 = on | off（未设置） | *高级。* 当格式允许时，共享内存的两张纹理之间直接互相复制，中间不经缓冲区（一次复制代替两次）。一次运行中为每帧 81 次复制、占显卡 8.4 ms。画面不应有变化。 | 可能节省 GPU 时间；未测量。 |
| `VICTORY_BAKE_EXACT` | 0 = off | on（未设置） | *高级。* 游戏把皮肤与装饰烘焙进自身纹理时，所读取的纹理严格按那一刻游戏内存中的内容取用。不开的话，整个场景里脸上都可能被烘上色斑。 | 未测量。 |
| `VICTORY_BAKE_SETTLE` | 0 = off | on（未设置） | *高级。* 此类烘焙读取游戏内存之前，先等显卡上仍在运行的工作完成。不开的话，皮肤会出现类似电视雪花的彩色噪点。 | 未测量。 |
| `VICTORY_BAKE_SOURCES` | 0 = off | on（未设置） | *高级。* 装饰烘焙绘制之前，只立即上传它实际用到的纹理。0 则上传整个世界的索引纹理（见 VICTORY_BAKE_TEXTURES_MS），可能造成最长 1.5 s 的停顿。 | 开启可避免烘焙时最长 1.5 s 的停顿。 |
| `VICTORY_BAKE_TEXTURES_MS` | 毫秒数 | 0（VICTORY_BAKE_SOURCES 开启时）；关闭时为 1500 | *高级。* 装饰烘焙之前，整轮纹理上传最多可运行多长时间。 | 取值越高越可能造成帧停顿。 |
| `VICTORY_COMMITTED_QUERY` | 1 = 旧方式 | off（未设置） | *高级。* 1 按旧方式用一个慢速调用向 Windows 查询游戏内存是否存在（每次查询最长 8.8 ms）。显卡显存占满时，这会让纹理处理每帧耗时 208-264 ms。 | 1 慢得多。 |
| `VICTORY_COPY_OVER_TITLE` | 0、title | zeros（未设置） | *高级。* 首次复制进游戏纹理时：未写入的部分初始为零。title 取游戏内存中已有的内容，可能是另一张纹理的字节（脸上的色斑）；0 两者都不采用。 | 未测量。 |
| `VICTORY_DUE_INDEX` | 1 = on | off（未设置） | *高级。* 纹理上传队列按各条目到期时间排序，每轮处理只查看到期条目，而不是全部 25,000-33,000 条。 | 在 RTX 3060 的一次 A/B 对比中更快：加锁时间更短，最长帧从 640 ms 降到 269 ms。 |
| `VICTORY_EARLY_TEXTURES_MS` | 毫秒数；0 = 从不 | 12 ms | *高级。* 每帧内纹理处理可花多少毫秒上传那些由着色器按编号选取、但尚无着色器请求过的纹理（从世界第一帧之前就开始）。 | 未测量。 |
| `VICTORY_EXACT_NO_WAIT` | 0 = off | on（未设置） | *高级。* 烘焙之前，对内存正被 Windows 重映射的纹理立即读取，仅当部分内容缺失时才等待。等待曾使一段过场动画中的纹理刷新每帧耗时 866 ms。 | 开启后过场动画中快得多。 |
| `VICTORY_FACE_HEADROOM_MB` | 0 到 512 MB | 256 MB | *高级。* 纹理预算中为首次上传前显示为黑色的纹理（脸部）预留空间，避免普通队列先把空间占满。 | 未测量。 |
| `VICTORY_FULL_CARD_PASS` | 0 = off | on（未设置） | *高级。* 显卡显存占满时，需要新显卡内存的纹理先搁置约四秒（或直到腾出空间），使处理继续更新其余可更新的纹理。0 则每轮处理都重新查看这些纹理。 | 未测量。 |
| `VICTORY_FULL_FINGERPRINT` | 1 = on | off（未设置） | *高级。* 检测纹理变化时，对纹理全部内存做哈希，而不是只哈希其中三个部分。能捕捉到分块哈希遗漏的流式载入变体（同一块内存里的另一件衬衫）。 | CPU 占用更高（对每张纹理整体做哈希）。 |
| `VICTORY_GONE_NEUTRAL` | 0 = off | on（未设置） | *高级。* 游戏已流式移出的纹理显示中性纹理，其内存回归时在队列中优先处理。0 则在处理再次轮到它之前保持黑色（衬衫、墙壁和脸部会一直发黑）。 | 未测量。 |
| `VICTORY_GPU_DETILE` | 1 = on；alt = 轮流开启 20 s、关闭 20 s | off（未设置） | *高级。* 在显卡上而非 CPU 上，把纹理从主机内存布局重新排布。 | 把纹理工作从 CPU 移到 GPU。 |
| `VICTORY_HEAP_LOOK_QUIET` | 1 = on | off（未设置） | *高级。* 堆处理为某次绘制查看槽位时，本次查看不会把该槽位标记为下一轮处理需复查。 | 未测量。 |
| `VICTORY_HEAP_RECHECK` | 0 = off | on（未设置） | *高级。* 着色器按编号选取的纹理在上传后复查，以捕捉后续变化。 | 未测量。 |
| `VICTORY_HEAP_SPREAD` | 0 = 旧方式 | on（未设置） | *高级。* 未发生写入而需复查的槽位分散到各轮处理中，每 16 轮轮到一批。0 则每 16 轮一次性复查全部，约耗时 115 ms。 | 0 会导致每 16 帧出现一次卡顿。 |
| `VICTORY_HEAP_TEXTURES` | 0 = off | on（未设置） | *高级。* 着色器按计算编号选取的纹理，在每帧预算内创建并上传，最近写入的优先。0 关闭此行为。 | 未测量。 |
| `VICTORY_HELD_LEVELS` | 0 = off | on（未设置） | *高级。* 游戏放入内存的纹理，只从其显示的第一个细节层级开始读取、保留并上传，而不是整体处理。更大层级的内存通常属于另一张纹理。 | 内存占用更少，无谓上传更少。 |
| `VICTORY_KEEP_SHOWN` | 0、1、2、checked | checked | *高级。* 新纹理仍在载入期间，纹理槽位显示什么。0：先无内容，再显示纯灰。1：若是同类纹理，显示旧纹理。2：任意同形状的旧纹理。checked：与 1 类似，但仅在纹理确实发生移动时使用，避免彩虹噪点或短暂显示其他角色的纹理。 | 无。 |
| `VICTORY_KEEP_VIEWS` | 0、1（0 = off） | 1 (on) | *高级。* 同一纹理被赋予不同视图时，槽位在新视图创建完成前继续显示旧视图。0 则按旧做法立即清空。 | 无。 |
| `VICTORY_LARGE_TEXTURE_FIRST` | 0、1（1 = on） | off（未设置） | *高级。* 多线程同步一批纹理时，最大的纹理最先开始。已送往显卡的内容不重排。 | 未测量。 |
| `VICTORY_LAZY_TEXTURES` | 0、1（0 = off） | 1 (on) | *高级。* 程序对游戏纹理的副本在纹理首次使用时才创建。0 则按旧做法，在游戏创建纹理时立即创建。 | 未绘制的纹理占用更少显存；未测量。 |
| `VICTORY_LAZY_TWINS` | 0、1（1 = on） | off（未设置） | *高级。* 部分深度纹理旁保留的颜色副本，在首次被需要时才创建。 | 未测量。 |
| `VICTORY_LEVELS_MIN_KB` | KB 数 | 1024 KB (1 MB) | *高级。* 配合 VICTORY_LEVELS_ON_DEMAND：细节层级随游戏载入才分配显存的最小纹理尺寸。更小的纹理按常规方式创建。 | 未测量。 |
| `VICTORY_LEVELS_ON_DEMAND` | 0、1、auto | victory.exe 中为 0 (off)；其余为 auto（显存不超过 8 GB 的显卡为 on） | *高级。* 纹理副本逐层占用显存，只为游戏实际载入的细节层级分配，而非一次性分配全部层级。victory.exe 中关闭，因为开启后植被会闪烁。 | 显存占用大幅降低（一次运行中有 2.2 到 3 GB 的层级未载入）；因画面原因默认关闭。 |
| `VICTORY_MAPPED_BY_PAGE` | 0、1（1 = on） | off（未设置） | *高级。* 逐页统计流式纹理已到达的比例，而不是每个 64 KB 块只取一个采样。 | 1 更慢：逐页统计曾让某一遍处理达到每帧 90 到 160 ms。 |
| `VICTORY_MAPPED_BY_VIEWS` | 0、1（0 = off） | 1 (on) | *高级。* 先从程序自身记录的已映射页读取流式纹理的到达比例。0 则按旧做法，每 64 KB 向 Windows 查询一次。 | 更快（CPU 占用更少）；未单独测量。 |
| `VICTORY_NEUTRAL_ALL_KINDS` | 0、1（0 = off） | 1 (on) | *高级。* 尚未载入的立方体、体积和一维纹理像平面纹理一样显示纯灰占位，而不是被读成黑色。0 则按旧做法显示为黑色。 | 无。 |
| `VICTORY_PARTIAL_WRITTEN` | 0、1（1 = on） | off（未设置） | *高级。* 观察到对部分载入纹理的写入后，下一帧即重新读取，而不是每 30 帧才复查一次。 | 未测量。 |
| `VICTORY_PLACED_COPIED` | 0、1（0 = off） | 1 (on) | *高级。* 置于程序已复制纹理的内存之上的纹理视图，按主机上的方式读取该纹理。不开的话，角色的妆容、胡茬和胡须会缺失，或显示另一张纹理，且每次启动都不同。 | 无。 |
| `VICTORY_PLACED_FILLER` | 0、1（1 = on） | off（未设置） | *高级。* 1 按旧做法在区分纹理时保留游戏纹理描述中未使用的填充字节。关闭后，仅在此处不同的同一纹理的两个视图共享一份副本，而不是两份。 | 1 占用更多显存（纹理副本重复）。 |
| `VICTORY_PLACED_FOLD` | 0、1（1 = on） | off（未设置） | *高级。* 将同一缓冲区不同偏移处的缓冲区视图视为同一类。默认关闭：开启后，角色的服装和帽子会在个别帧切换到其他变体。 | 未测量。 |
| `VICTORY_PLANE_ASIDE` | 0、1（1 = on） | off（未设置） | *高级。* 转换部分深度纹理的小型辅助程序在独立线程上运行，使绘制线程不在驱动中等待；在此类程序完成前，纹理保持原样。 | 未测量。 |
| `VICTORY_PLANE_PIN` | 0、1（1 = on） | off（未设置） | *高级。* 1 按旧做法，读取 CPU 写入的图像平面之前总是先获取内存映射锁。关闭后，先不加锁读取，仅在缺页时再加锁重试。 | 1 更慢：一次测试中每帧约有 4.9 ms 在等待。 |
| `VICTORY_PLANE_SAME` | 0、1（0 = off） | 1 (on) | *高级。* CPU 写入的简单图像平面（单层级 8 位纹理）仅在发生变化时重新上传。0 则每帧都为每个使用它们的绘制列表上传。 | 更快（CPU 占用更少）：一段过场动画中上传曾达到每帧约 19 ms、25 MB。 |
| `VICTORY_POOL_SMALL` | 0、1（0 = off） | victory.exe 中为 0 (off)；其余为 on | *高级。* 64 KB 及以下的纹理按 4 KB 步长打包，而非 64 KB 步长。victory.exe 中关闭，因为开启后树木会闪烁消失又出现。 | 显存占用大幅降低：在 RTX 2060（Series S）上约少 800 MB、帧率高 10 到 13 fps；因画面原因默认关闭。 |
| `VICTORY_POOL_SMALL_APART` | 0、1（0 = off） | 1 (on) | *高级。* 配合 VICTORY_POOL_SMALL：小纹理使用独立内存块，绝不与更大的纹理共享。混用时，房屋墙壁会发黑。 | 未测量。 |
| `VICTORY_PRELUDE_RECHECK` | 0、1（0 = off） | 1 (on) | *高级。* 配合 VICTORY_PRELUDE_UPLOADS：纹理上传在其绘制列表发出时复查一遍，以防程序在列表记录之后写入了该纹理。0 则按旧做法跳过该检查。 | 未测量。 |
| `VICTORY_PRELUDE_UPLOADS` | 0、1（1 = on） | victory.exe 中为 1，其余为 off | *高级。* 纹理是否需要上传，在其绘制列表发出时判定，而非列表记录时，使上传携带最新字节。不开的话，视频可能显示旧画面，流式纹理晚一帧到达。 | 未测量。 |
| `VICTORY_QUEUE_BATCH` | 0、1（0 = off） | 1 (on) | *高级。* 同步纹理槽位的处理分批把结果告知纹理队列，每批只获取一次队列锁。0 则按旧做法为每个槽位加锁。 | CPU 等待更少；未单独测量。 |
| `VICTORY_QUEUE_BATCH_MAX` | 1 到 4096 之间的数字 | 64 | *高级。* 加锁之前累计多少条纹理队列变更。 | 取值越高，加锁次数越少；未测量。 |
| `VICTORY_QUEUE_HOST_TEXTURES` | 0、1（0 = off） | victory.exe 中为 0 (off)；其余为 on | *高级。* 显卡自身绘制的纹理是否放入纹理更新队列。它们从不需要更新，排除后队列能更快处理其他纹理。 | 0 意味着队列工作更少（一段过场动画中占用的多数槽位都无事可做）。 |
| `VICTORY_QUEUE_MARKS` | 0、1（0 = off） | 1 (on) | *高级。* 线程无需加锁即可查看纹理队列占用了哪些槽位，仅在有变更时才加锁。0 则每次都加锁。 | 更快：此前一次 150 s 的运行中，其他线程为该锁等待了 33 到 44 s。 |
| `VICTORY_QUICK_MIRROR` | 0、1（0 = off） | 1 (on) | *高级。* 已按记录创建的资源槽位无需加锁即可识别。0 则按旧做法加锁。 | 未测量。 |
| `VICTORY_RECHECK_SOON` | 0、1（0 = off） | 1 (on) | *高级。* 被发现发生无通知变化的纹理在下一帧复查，而非四帧之后。 | 未测量。 |
| `VICTORY_REFRESH_LOCKLESS` | 0、1（1 = on） | off（未设置） | *高级。* 先不加内存映射锁读取纹理内存，仅当其间未发生重映射时才保留本次读取结果。 | 未测量。 |
| `VICTORY_REUPLOAD_WHEN_FULL` | 0 = off | on（未设置） | *高级。* 显卡上已有副本的纹理，即使显卡没有空间容纳新纹理也继续更新。0 则在显存占满时停止这些更新。 | 未测量。 |
| `VICTORY_RIPE_BLOCKS` | 块数（0 = 无） | victory.exe 中为 0，其余为 12 | *高级。* 预先创建多少个 64 MB 纹理内存块，使新纹理不会落入显卡可能尚未可见的块。为应对设备丢失（崩溃）而加入；victory.exe 将其关闭。 | 取值大于 0 时占用更多显存。 |
| `VICTORY_SHARED_ZEROS` | 0 = off | on（未设置） | *高级。* 初始为零的纹理从显卡上一块共享零缓冲清零，而非每次新建上传缓冲。 | 更快（CPU 占用与总线流量更少）。 |
| `VICTORY_SHOW_AFTER` | 0、1 | victory.exe 中为 1 (on)，其余为 off | *高级。* 槽位中的新纹理在显卡上传完成后才显示。立即显示曾导致新纹理触发设备丢失（崩溃）。 | 崩溃更少；新纹理可能晚一帧显示。 |
| `VICTORY_SHOW_NEW_LATER` | 1 = on | victory.exe 中为 1 (on)，其余为 off | *高级。* 新创建的纹理要等此前已开始的全部显卡工作完成后才在槽位中显示；在此之前槽位保留旧纹理。避免显卡读取尚在设置中的纹理而崩溃。 | 崩溃更少；新纹理可能稍晚出现。 |
| `VICTORY_SMALL_COPY_KB` | KB 数（至少 16） | 256 KB | *高级。* 配合 VICTORY_SMALL_WHEN_FULL：显卡空间不足时，由较小层级构成的纹理可占用的最大尺寸。 | 显卡显存占满时，取值越高占用显存越多。 |
| `VICTORY_SMALL_WHEN_FULL` | 0 = off | on（未设置） | *高级。* 显卡没有空间容纳新纹理时，改用更小、更模糊的层级创建，而不是等待。长时间游戏中等待会导致表面发黑或纹理错误。 | 显存占满时更少出现黑色或错误纹理；在腾出空间前纹理可能偏模糊。 |
| `VICTORY_STAGED_ASK_ALL` | 1 = on | off（未设置） | *高级。* 按旧做法向 Windows 查询每个暂存纹理的内存是否已映射，而非采用更快的检查方式。 | 更慢（CPU 占用更高）。 |
| `VICTORY_STAGING_POOL` | 0 = 跟随 VICTORY_TEXTURE_POOL | on（未设置） | *高级。* 纹理上传从共享池中取用暂存内存。不开的话，每次上传都自建缓冲并等待其就绪，在 16 GB 内存的 PC 上慢得多。 | 更快，卡顿更少。 |
| `VICTORY_STALE_TEXTURES` | 0、overlap | start rule（未设置） | *高级。* 游戏写入新纹理视图时，同一块内存的哪些旧视图算作过期。0：永不过期；overlap：存在重叠即过期（旧规则）。 | 未测量；改动可能显示错误纹理。 |
| `VICTORY_STREAM_NOTICE` | 0 = off | on（未设置） | *高级。* 已载入的数据进入内存时通知图形侧，使数据到达前从这些页面复制的纹理被重新复制。0 可能导致纹理显示旧数据。 | 未测量。 |
| `VICTORY_SWEEP_UNMAPPED` | 0 = off | on（未设置） | *高级。* 优先释放游戏已流式移出的纹理副本，不论显卡占用情况如何。 | 显存占用更少。 |
| `VICTORY_TABLED_REREAD` | 1 = on | victory.exe 中为 1 (on)，其余为 off | *高级。* 同一帧内稍后经表格再次读取的纹理槽位，随即从上传队列移出，而不是等待队列轮次、滞后 8 帧。 | CPU 占用更少；纹理更新更及时。 |
| `VICTORY_TABLED_TEXTURES` | 1 = on | off（未设置） | *高级。* 按旧做法，把绘制经表格读取的纹理槽位保留在按索引选取的纹理队列中。 | 未测量。 |
| `VICTORY_TEXBACK_FULL_OVERWRITE` | 1 = on | off（未设置） | *高级。* 显卡写入的纹理回传供游戏 CPU 读取时（海面波浪图，船只浮于其上），若某张图像覆盖整张纹理，则跳过旧字节。 | CPU 占用更少；未测量。 |
| `VICTORY_TEXBACK_SAME` | 1 = on | off（未设置） | *高级。* 此类纹理回传供游戏 CPU 时，只把有差异的字节写入游戏内存。 | 未测量。 |
| `VICTORY_TEXSPK_PASS_MS` | 毫秒数（1 到 1000；0 = off） | victory.exe 中为 8 ms，其余为 off | *高级。* 所有纹理上传处理每帧合计可占用的最长时间；其余部分等待下一帧。密集流式载入期间，纹理可能晚一帧或更久出现。 | 更快：一次测试中在世界里行走为 39.4 到 47.0 fps（RTX 4090）。 |
| `VICTORY_TEXTURE_AWAY_MS` | 毫秒数（0 = 立即） | 3000 ms | *高级。* 纹理内存保持未映射多久后才清空其槽位。游戏通过取消映射再重新映射来移动纹理；立即清空曾导致脸部、海报和袖子最长 2 s 发黑。 | 取值越高，内存保留时间略长。 |
| `VICTORY_TEXTURE_BACK` | 1、0，或形如 256x256f41,... 的列表 | 四类水面纹理（未设置） | *高级。* 显卡写入的哪些类型纹理回传到游戏内存供其 CPU 读取。默认类型为海面高度图与位移图：缺少它们船会下沉。0：无。 | 每个此类列表约回传 1 MB；0 略快，但船会下沉。 |
| `VICTORY_TEXTURE_BUDGET_MB` | MB 数 | 无上限（未设置） | *高级。* 游戏纹理内存占用的硬性上限；超出后拒绝新纹理。设为 5000 时曾导致整个房间发黑。VICTORY_TEXTURE_SOFT_MB 是更安全的限制。 | 显存占用更少；取值过低时纹理会缺失（变黑）。 |
| `VICTORY_TEXTURE_CATCHUP` | 0 = off | victory.exe 中为 1 (on)，其余为 on | *高级。* 等待纹理多达数千张时（场景开头几分钟），只要显卡尚有空间，纹理处理每帧可用三倍的字节额度与时间，直到积压清空。 | 场景切换后纹理载入更快；在此期间每帧工作量更大。 |
| `VICTORY_TEXTURE_COPY` | 1 = on | off（未设置） | *高级。* 通过较慢的 Windows 内核副本读取纹理，而非就地读取。保留它仅用于排查一处旧的设备丢失诱因；两次开启测试的运行都崩溃了。 | 更慢：每 MB 代价约为两倍。 |
| `VICTORY_TEXTURE_FILL` | 0 = off | on（未设置） | *高级。* 纹理刷新时即使发现部分内存缺失，仍用已有内容填充上传缓冲。不开的话，完好的纹理层级会被当作零上传（黑色纹理）。 | 无值得一提的影响；0 可能显示黑色纹理。 |
| `VICTORY_TEXTURE_FIRST_UPLOAD_MB` | MB 数（0 到 512） | 128 MB | *高级。* 为尚未显示过的纹理（上传前绘制为黑色）在常规纹理额度之外额外允许的空间。0 保持严格额度。 | 显存略增；黑色表面更少。 |
| `VICTORY_TEXTURE_FIRST_UPLOAD_WINDOW_MB` | MB 数 | 显卡剩余空闲空间（未设置） | *高级。* 一个时间窗口内可用于纹理首次上传的额度，避免一整帧的脸部纹理被一次性上传。 | 未测量。 |
| `VICTORY_TEXTURE_FIRST_UPLOAD_WINDOW_MS` | 毫秒数 | 5000 ms | *高级。* 纹理首次上传时间窗口的长度。 | 未测量。 |
| `VICTORY_TEXTURE_GUARD` | 0 = off | on（未设置） | *高级。* 监控游戏已映射内存中的纹理写入，仅在被写入时复查。0 则按旧做法每次检查都复查全部纹理（一次测试中每帧 51 ms）。 | 更快（CPU 占用更少）。 |
| `VICTORY_TEXTURE_HOT` | 0 = off | on（未设置） | *高级。* 发生未观察到写入的变化的纹理，会在一段时间内逐帧检查。不开的话，视频和加载动画会在新旧画面之间闪烁。 | CPU 略增；视频不再闪烁。 |
| `VICTORY_TEXTURE_ONCE` | 0 = off | on（未设置） | *高级。* 仅使用一次的上传缓冲直接填充，不为其建立写入监控。 | CPU 占用更少。 |
| `VICTORY_TEXTURE_POOL` | 0 = off | victory.exe 中为 1 (on)，其余为 on | *高级。* 游戏纹理及其上传缓冲从一次性创建的大块 64 MB 块中切分，而非各自单独分配。不开的话，载入时世界约四十秒没有纹理。 | 纹理载入更快。 |
| `VICTORY_TEXTURE_SAME` | 0 = off | on（未设置） | *高级。* 自上次上传以来内存未变化的纹理不再重复上传。一帧中重复上传的内容有一半完全相同。 | 更快（CPU 占用与总线流量更少）。 |
| `VICTORY_TEXTURE_STAGE_MB` | MB 数 | 按显卡内存：96 MB（6 GB 及以下）、192 MB、256 MB（超过 12 GB）、384 MB（20 GB 及以上） | *高级。* 每帧可上传多少 MB 纹理。取值越高，清空大量纹理积压所需帧数越少。 | 取值越高：纹理载入越快，每帧工作量越大。 |
| `VICTORY_TEXTURE_STAGE_MS` | 毫秒数 | victory.exe 中为 24 ms，其余为 250 ms | *高级。* 单轮纹理上传处理可占用的最长时间；其余部分等待下一帧。曾有一次一次性上传 192 MB，使每帧耗时 1.6-2.2 s。 | 取值越低：长帧越少，纹理载入越慢。 |
| `VICTORY_TEXTURE_TURN_SPREAD` | 1 = on | off（未设置） | *高级。* 把大型纹理的周期性检查更均匀地分散到各帧，避免一帧承担大部分工作。 | 未测量。 |
| `VICTORY_UNORDERED_NOW_KB` | KB 数（0 = 无） | 1024 KB | *高级。* 不超过此尺寸的纹理，在其视图被写入时即在显卡上生成副本，而非延后处理。 | 未测量。 |
| `VICTORY_UPLOAD_AHEAD` | 0、1 | victory.exe 中为 1 (on)，其余为 off | *高级。* 新纹理的首次上传在创建后随即走独立复制队列，避免其有一两帧呈黑色或灰色。 | 纹理显示更早；在 RTX 4070 上，独立复制队列曾拖慢部分处理。 |
| `VICTORY_UPLOAD_GUARD` | 0 = off | on（未设置） | *高级。* 若从游戏内存上传某纹理的时机晚于程序自身写入该纹理的时刻，则跳过该次上传。不开的话，脸部有时会在整个场景中显示噪点。 | 无值得一提的影响。 |
| `VICTORY_WIDE_TEXTURES` | 0 = off | on（逻辑处理器 4 个及以上时） | *高级。* 一批提交的纹理在多个线程上检查并准备。 | 更快（主线程每帧约少 5 ms）。 |

</details>

<details><summary><b>Sending work to the GPU</b>（向 GPU 提交工作，91 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_ASYNC_SUBMIT` | 0, 1 | off (not set) | *高级。* 显卡的工作由本程序的一个线程按顺序准备并发送。帧生成需要此项或 THIN LISTS；victory.exe 已开启 THIN LISTS，本身就完成了这件事，因此只有在 THIN LISTS 关闭时此项才有意义。也见于 F1：ADVANCED > ASYNC SUBMIT (FRAME GEN WITHOUT THIN)。 | 仅在 THIN LISTS 关闭时需要。 |
| `VICTORY_BIND_CACHE` | 0 = off | on (not set) | *高级。* 已绑定的渲染目标在下一次绘制时不再重复绑定。0 则每次都重新绑定。 | 未测量。 |
| `VICTORY_CARD_AWAKE` | 1 = on, turns = on and off in turn | off (not set) | *高级。* 通过运行一个极小的计算任务，在两次提交之间维持显卡频率，避免显卡在帧内短暂的空闲间隙降频。victory.exe 中未使用：在游戏里它更慢，还拖住了一个菜单。 | 在游戏中更慢：RTX 4070 Ti SUPER 上为 17.4 fps，对照 19.0 fps。 |
| `VICTORY_CARD_STEPS` | 0, 1, 2 | victory.exe 中为 2，其他情况为 0 | *高级。* 原先让 CPU 等待显卡的步骤改由显卡按顺序完成：1 处理常量缓冲区，2 还会处理游戏的缓冲区拷贝。仅在 RELAY stage 2 下生效。画面异常时调低此项。也见于 F1：ADVANCED > CARD STEPS。 | 2 更快（CPU 等待更少）。 |
| `VICTORY_CARD_STEPS_JOIN` | 字节数；0 = off | off (not set) | *高级。* 配合 CARD STEPS：同一缓冲区拷贝中、相距不超过该字节数的读取会合并为一次拷贝。 | 未测量。 |
| `VICTORY_CARD_STEPS_LEARN` | 1 = on | off (not set) | *高级。* 配合 CARD STEPS：学习游戏延迟写入了哪些内存页，并让读取这些页的提交等待。修复过场动画中蒙皮角色和小船每秒数次顶点错位（三角形拉伸）的问题。 | 未测出代价（处于各次运行的波动范围内）。 |
| `VICTORY_CLOSE_LEAN` | 0, notes，或其他任意值 | 0 (off) | *高级。* 列表关闭时省略的内容：notes 不拷贝仅用于日志的备注；其他任意值还会省略将临时缓冲区恢复到平常状态的操作。 | 未测量。 |
| `VICTORY_COMING_AT_SUBMIT` | 1 = on | off (not set) | *高级。* 与列表录制并行运行的纹理和缓冲区通道，改为在列表提交时等待其完成，而非在列表关闭时等待。 | 未测量。 |
| `VICTORY_CUT_WAITING` | 1 = on | off (not set) | *高级。* 合并后的提交在第一个必须等待先前工作的部分之前切开，使前面的部分无需等待即可送往显卡。仅在 RELAY stage 2 下生效。 | 未测量。 |
| `VICTORY_CUT_WAITS` | 0 = off | on (not set) | *高级。* 游戏的列表在其等待内存值的位置切开，逐段运行，与主机上一致。0 像以前一样保留整个列表，此时两个列表可能互相等待并以错误顺序运行。 | 未测量。 |
| `VICTORY_CUT_WRITES` | 1 = on | off (not set) | *高级。* 列表在游戏工作末尾写入的每个值之后立即切开，使其他队列在显卡执行到该处时即可看到该值，与主机上一致。默认关闭，因为此后每次这样的写入都会成为一次独立提交。 | 提交次数增多。 |
| `VICTORY_FRESH_OPEN` | 0 = off | on (not set) | *高级。* 每个游戏列表在提交时获得的空列表保持打开，供游戏下一次重置使用，而非关闭后再次重置。两种情况下显卡运行结果相同。 | 未测量。 |
| `VICTORY_GROUP_WAITS` | named, ended | all (not set) | *高级。* 游戏的哪些屏障组需要等待所有先前的着色器写入：全部等待，仅等待标注了着色器写入的组，或仅等待结束这些写入的组。 | 未测量。 |
| `VICTORY_HEAP_PASS_ASIDE` | 0 = off | on (not set) | *高级。* 遍历堆缓冲区视图的通道在独立线程上运行，与游戏录制并行；此前它占用录制线程 12-17 ms，并使提交等待。 | 开启更快。 |
| `VICTORY_HEAP_SYNC` | 0 = off, all | on (not set) | *高级。* 每次提交时把游戏的描述符记录同步到显卡堆中，新的表记录则留给使用它们的绘制处理。all 会像最初那样立即镜像每条新记录（每帧 120-600 ms）；0 不做任何同步。 | all 慢得多。 |
| `VICTORY_HEAP_SYNC_ASIDE` | 0 = off | on (not set) | *高级。* 该堆同步在独立线程上运行，与提交准备的其余部分并行，而非排在其前面（占用提交线程每帧 13 ms）。 | 开启更快。 |
| `VICTORY_HEAP_SYNC_AT_SUBMIT` | 1 = on | victory.exe 中为 1 (on)，其他为 off | *高级。* 游戏的图形记录（描述符堆）在工作排队等待发送期间更新到最新，而非由发送线程稍后处理。仅在排查问题时改动此项。 | 更快：不开此项时，发送线程每帧为此等待 2.7 到 5.8 ms。 |
| `VICTORY_HEAP_SYNC_EARLY` | 毫秒数；0 = none | 4 ms | *高级。* 堆同步线程在自行执行一轮同步之前，等待提交多久，以便留给帧内首次提交的工作更少。 | 未测量。 |
| `VICTORY_HEAP_SYNC_FIRST` | 1 = on | victory.exe 中为 1 (on)，其他为 off | *高级。* 提交所对应的游戏图形记录（描述符堆）更新最先启动，先于提交其余部分的规划，从而与该工作重叠。仅在排查问题时改动此项。 | 更快（发送线程的 CPU 等待更少）。 |
| `VICTORY_HELPERS_RAISED` | 0, 1 (1 = on) | 1 (on) | *高级。* 提高帧所等待的辅助线程优先级，使其先于游戏自身的线程。关闭则恢复为普通优先级。 | 在核心数较少的 CPU 上更快：6 核 i5-12400F 上测得 8.6 到 9.6 fps（CPU 等待更少）。 |
| `VICTORY_HELPER_PRIORITY` | -2 到 2 的线程优先级（1 = above normal） | victory.exe 中为 1 (above normal)；其他情况未设置（辅助线程仍以高于普通的优先级运行） | *高级。* 本程序中每一帧等待的线程的优先级。高于普通可防止被游戏自身线程挤占。游戏的音频解码器运行在同一级别，以避免 8 核 CPU 上声音卡顿。 | 更快：一段过场动画中最差的一秒从 74.8 ms 降到 63.8 ms。 |
| `VICTORY_INDIRECT_BATCH` | 0, 1, 2, 3 (0 = off) | victory.exe 中为 2，其他为 1 | *高级。* 由显卡自行确定大小的绘制分批检查并发送，而非逐个进行。档位越高合并批次越大（3 在 2 之外未经测试）。画面缺块时调低此项。也见于 F1：ADVANCED > INDIRECT BATCH。 | 更快（CPU 占用更少、GPU 等待更少）：一个测试帧从 84.6 ms 降到 75.3 ms。 |
| `VICTORY_INDIRECT_CARD_BUDGET` | 0, 1 (0 = off) | 1 (on) | *高级。* 绘图列表可执行的间接工作量的安全上限保存在显存中。0 则像以前一样保存在 CPU 可见的内存中。 | 预期更快（每次检查不再跨越 PCIe 总线）；未测量。 |
| `VICTORY_INDIRECT_MERGE` | 0, 1 (1 = on) | off (not set) | *高级。* 将背靠背、无需任何不同状态的间接绘制合并为一次对显卡的调用。属于试验项；即使关闭，日志也会统计有多少可以合并。 | 未测量。 |
| `VICTORY_INDIRECT_REST` | 0, 1 (1 = on) | off (not set) | *高级。* 当某个间接绘制请求的数量超过其列表安全上限剩余额度时，1 让它用尽剩余额度，使该列表中之后的所有绘制一并跳过。关闭时仅跳过这一超额绘制，之后的有效绘制照常运行。 | 无。 |
| `VICTORY_INDIRECT_WIDE` | 0, 1, force | NVIDIA 和 AMD 显卡上为 on（未设置） | *高级。* 让游戏超大的平铺光照任务在支持的显卡上完整运行（超过 65,535 个组）。若在 65,535 处截断，画面最下方（或 4K 下人物面部）会出现条纹和色块，沿用旧光照。0 截断这些任务；force 在其他显卡上也允许。 | 未测出影响；0 会使光照工作未完成。 |
| `VICTORY_INDIRECT_WINDOW` | 0, 1 (1 = on) | victory.exe 中为 1，其他为 off | *高级。* 从同一缓冲区逐条读取记录的间接绘制，按一个记录窗口批量检查，而非在每次绘制前单独发起一个 GPU 任务。 | 更快（绘制与计算之间的 GPU 切换更少；每帧有数千次绘制）。 |
| `VICTORY_JOIN_LISTS` | 列表数量 | 48 | *高级。* 在 VICTORY_JOIN_PARTS 大于 1 时，单次合并块中提交给显卡的绘图列表最大数量。 | 未测量。 |
| `VICTORY_JOIN_PARTS` | 数值；F1 中为 8 或 1 (off) | victory.exe 中为 8，其他为 1 (off) | *高级。* 游戏工作合并为多少份送往显卡。8 发送的块更少、更大。也见于 F1：ADVANCED > JOIN PARTS。 | 8 的 CPU 占用更低。 |
| `VICTORY_LATE_FILLS` | 0, 1 (1 = on) | off (not set) | *高级。* 若一次提交的小块数据填充位于游戏延迟写入的页上，立即发送该提交；由辅助线程在显卡执行前一刻完成这些填充，与主机上一致，而非让提交等待。 | 旨在减少显卡空转的等待；默认关闭。 |
| `VICTORY_LATE_WAIT` | 0, 1, 2, 3 (0 = off) | 3（配合已开启的 relay） | *高级。* 允许提交送往显卡而不必等待各自完成，使 CPU 与显卡同时工作。档位越高需要等待的情形越少。0 等待每一次提交。 | 更快：不开此项时 CPU 与显卡轮流工作（一次运行中，446 ms 的帧里有 194 ms 在等待）。 |
| `VICTORY_LATE_WAIT_LISTS` | 列表数量 | 256 | *高级。* 程序停下来整理之前，显卡上在飞的绘图列表最大数量。在此之前每个列表都会占用描述符槽和上传内存。 | 128 时 CPU 每帧停顿 92 到 103 ms，显卡空闲；数值越低越慢。 |
| `VICTORY_LATE_WAIT_WRITES` | 0, 1 (0 = off) | 1 (on) | *高级。* 写入游戏可能监视的值的提交也可以保持在飞状态。0 则在这些提交发送后立即整理，以便立刻通知游戏。 | 0 更慢（等待更多）；未测量。 |
| `VICTORY_LAZY_PRELUDE` | 0, 1 (0 = off) | 1 (on) | *高级。* 在绘图列表之前运行的小型准备列表仅在该列表首次需要时创建。0 像以前一样随每个列表创建一个。 | 占用对象更少（每个列表减半）。 |
| `VICTORY_LEARN_FORGET` | 数值（0 = 永不） | 8 | *高级。* 程序学习游戏延迟写入了哪些内存（这正是蒙皮角色和小船出现拉伸三角形的原因），并延后处理这些读取。此处设定：一个这样的页被发现未发生变化多少次后才会被遗忘。 | 未测量。 |
| `VICTORY_LIST_POOL` | 0, 1 (0 = off) | 1 (on) | *高级。* 已运行过的绘图列表重复使用。0 像以前一样每次新建并丢弃。 | 未测量。 |
| `VICTORY_LIST_PRIORITY` | -2 到 2 的线程优先级 | 未设置（同 VICTORY_HELPER_PRIORITY；固定在单个 X3D 缓存核上时低于普通） | *高级。* 翻译游戏绘图列表的线程的优先级。 | 一次测试中，将其降到普通以下后，每次列表调用慢约 5%。 |
| `VICTORY_LIST_VIEWS` | 0, 1 (0 = off) | 1 (on) | *高级。* 绘图列表对其各张表所持有的每种资源视图只创建一次。0 则每张表都重新创建。 | 未测量。 |
| `VICTORY_MESH_REST` | off, bind, draw | Intel 显卡上为 bind，其他为 off | *高级。* 针对 Intel Arc 显卡的变通方案：录制其他工作时若网格着色器保持设置会导致挂起，因此先设置一个普通着色器替代。draw 还会绘制一个不可见点，供需要它的驱动使用。 | 每帧多几次着色器绑定；已记入日志。 |
| `VICTORY_NARROW_BARRIERS` | 0, 1 (1 = all)，或 place, groups, legacy, sync 的逗号列表 | off (not set) | *高级。* GPU 各段工作之间的等待只覆盖实际用到的部分，而非全部。列表形式可单独开启各部分，以定位是哪一部分导致画面异常。也见于 F1：ADVANCED > NARROW GPU BARRIERS。 | 可能更快。画面异常时关闭此项。 |
| `VICTORY_OFF_LINE` | 0, 1 (1 = on) | off (not set) | *高级。* 在拆分提交（VICTORY_SUBMIT_SPLIT=1）下，部分描述符写入从准备线程移到发送线程。 | 来源环境中帧长缩短约 1.7 ms（i9-12900K + RTX 4090）；此处未测量。 |
| `VICTORY_PARK_TABLES` | 0, 1 (1 = on) | off (not set) | *高级。* 在 VICTORY_SHARED_TABLES=1 下，共享资源表保留给本帧后续的绘图列表，而非在其首个列表运行完后立即归还。 | 未测量。 |
| `VICTORY_PASSES_HOT` | 微秒数（0 = off） | victory.exe 中为 1，其他为 0 (off) | *高级。* 每次提交开始时唤醒辅助线程，并让空闲线程保持醒着等待下一个任务，持续该时长，而非休眠。数值过大会使 CPU 核心空转。 | 设为 1 时更快：某条路径上最长帧从 525 ms 降到 145 ms。数值过大可能拖慢繁忙的 CPU。 |
| `VICTORY_PLACED_FILLS` | 0, 1 (1 = on) | off (not set) | *高级。* 读取刚由拷贝写入内容的小块数据填充，直接从显卡获取，而非让提交等待显卡先前工作完成。也见于 F1：ADVANCED > CONSTANTS AFTER PLACED COPIES。 | 部分 PC 上更快：RTX 3060 上帧中位数从 192.6 ms 降到 100.8 ms。属于试验项。 |
| `VICTORY_PLACED_ORDER` | 0, 1 (0 = off) | 1 (on) | *高级。* 绘图列表内的缓冲区拷贝，只按顺序挡住其后的显卡侧步骤，并在其后拆分提交，而非整个提交等待。0 像以前一样检查整个提交。 | 更快：此前整个提交会等待 40 到 60 ms。 |
| `VICTORY_PLACED_READS` | 0, 1 (1 = on) | off (not set) | *高级。* 仅读取列表中先前拷贝所写内容的小块数据填充，在显卡上直接从拷贝源完成，而非让提交等待显卡。 | 旨在减少等待（开场小船过场动画中每帧有 9 到 14 ms）；默认关闭。 |
| `VICTORY_PORT_CBV` | 1 = on | off (not set) | *高级。* 着色器直接在常量数据所在位置读取，而非从每次提交时制作的副本读取。属于试验性的渲染器移植。改动此项会使着色器重新构建，重建完成前会有卡顿。 | 未测量。 |
| `VICTORY_QUERIES` | 0, 1 (1 = on) | off (not set) | *高级。* 游戏的可见性检查（遮挡查询）在显卡上测量。关闭时每次检查都返回“可见”，虽然安全，但会让游戏绘制被遮挡的物体。 | 未测量。 |
| `VICTORY_QUIET_WAITS` | 0, 1 (1 = on) | victory.exe 中为 1，其他为 off | *高级。* 若自上次完整 GPU 等待以来没有录制任何写入操作，则省略这次完整等待。游戏常常连续要求两三次等待，中间没有任何写入。 | 更快：该组调整使某条 1440p 路径从 15.7 fps 提升到 17.4-18.4 fps。 |
| `VICTORY_READY_ONCE` | 0, 1 (0 = off) | 1 (on) | *高级。* 绘图列表再次读取某张资源表时，若自上次以来没有任何变化，就保持原样。0 则每次绘制都重新遍历所有条目。 | CPU 占用更低；未单独测量。 |
| `VICTORY_RELAY` | 0, 1, 2 (0 = off) | 2 | *高级。* 由独立线程把游戏的绘制工作送往显卡，并允许工作保持在飞状态。档位越高越快。部分 PC 上可能出现三角形异常：若如此则调低此项。也见于 F1：ADVANCED > RELAY (SPEED, TRIANGLES)。 | 2 的 CPU 时间最少。 |
| `VICTORY_RELAY_COPY` | 1 = on | victory.exe 中为 1 (on)，其他为 off | *高级。* 显卡算出的结果通过显卡独立的拷贝队列回传，而非排在绘制工作之后等待。避免程序在显卡完成一帧时停住。 | 更快（CPU 侧等待更少）。 |
| `VICTORY_ROOT_SAME` | 1 = on | off (not set) | *高级。* 若某次绘制绑定的缓冲区视图与前一次相同，复用此前的查找结果，而非重新查找。 | CPU 占用更低；未测量。 |
| `VICTORY_ROOT_SRV_DIRECT` | 1 = on | off (not set) | *高级。* 恢复为绑定部分游戏缓冲区时不设大小限制。默认关闭，因为着色器越过缓冲区末尾读取时会访问已释放内存，导致设备被移除（崩溃）。 | 未测量；有崩溃风险。 |
| `VICTORY_RYZEN_PREP` | 1 = on | off (not set) | *高级。* 准备显卡工作时启用两项可选的 CPU 捷径：大块快照拷贝使用流式存储（在支持 AVX 的 CPU 上），缓冲区槽位在线程间采用不同的拆分方式。面向 AMD Ryzen CPU。 | 此处未测量。 |
| `VICTORY_SAME_RECORDS` | 0 = off | on (not set) | *高级。* 游戏把描述符记录拷贝到与其现有值相同的内容时，不执行写入。0 则始终写入。 | CPU 占用更低。 |
| `VICTORY_SAME_TABLES` | 1 = on | off (not set) | *高级。* 配合 VICTORY_SHARED_TABLES：描述符槽位耗尽时，某次绘制复用本帧另一列表创建的相同表，而非被丢弃。在强光闪烁场景中可挽救部分绘制。 | 未测量。 |
| `VICTORY_SEND_FREE_FIRST` | 1 = on | off (not set) | *高级。* 必须等待显卡先前工作的提交会被拆分：其前面不需要该工作结果的列表立即送往显卡，避免显卡空闲。 | 可能让显卡更忙碌；未测出收益。 |
| `VICTORY_SEND_PASS_ASIDE` | 1 = on | off (not set) | *高级。* 与 VICTORY_SEND_PASS_AWAY 相同：写入变更字的小型计算通道在独立线程上创建，因此在着色器缓存为空时其创建过程不会阻塞游戏。 | 避免首次启动时可能出现的长时间停顿。 |
| `VICTORY_SEND_PASS_AWAY` | 1 = on | off (not set) | *高级。* 在显卡上写入变更字的小型计算通道在独立线程上创建。若在提交线程上创建，一次运行中缓存为空时它等待了 30 多秒，最终被游戏看门狗终止运行。 | 避免首次启动时可能出现的长时间停顿。 |
| `VICTORY_SETTLE_UNLOCKED` | 1 = on | off (not set) | *高级。* 游戏等待先前工作时，该等待不再持有提交锁，提交线程可在此期间继续工作。 | CPU 等待更少；未测量。 |
| `VICTORY_SHAPE_CACHE` | 1 = on | off (not set) | *高级。* 每个翻译线程各自保存已知视图形状的副本，而非在锁保护下共同读取一张共享表。两次测试运行的中位数快约 9%，但并不稳定。 | CPU 占用可能更低；尚未证实。 |
| `VICTORY_SHARED_TABLES` | 1 = on | off (not set) | *高级。* 某列表新建的描述符表，由本帧其他请求相同表的列表复用。 | 描述符槽占用更少；未测量。 |
| `VICTORY_SLOTS_BITMAP` | 1 = on | off (not set) | *高级。* 使用更快的位图搜索查找空闲描述符槽。默认关闭，因为开启后角色上的绘制可能误用其他绘制的描述符（出现块状、透明的斑块）。 | 未测量；会破坏画面。 |
| `VICTORY_SLOT_HOLDS` | 0 = off | on (not set) | *高级。* 描述符槽在被复用之前，会维持其指向的临时内存存活。此条是在一次着色器读取已释放临时内存导致的崩溃之后加入的。 | 崩溃更少；内存占用略增。 |
| `VICTORY_SPANS_QUICK` | 0 = off | victory.exe 中为 1 (on)，其他为 on | *高级。* 游戏写入描述符槽时跳过不必要的记账工作。一次测试中从 16 ms 等待里省下 4 ms。 | 更快（CPU 占用更低）。 |
| `VICTORY_SPLIT_WAITS` | 0 = off | on (not set) | *高级。* 提交在游戏的等待处按列表逐段挂起，而非整体挂起。整体挂起提交会使游戏各队列互相等待，每帧约 2.5 s。 | 更快；0 极慢。 |
| `VICTORY_SUBMIT_CORE` | 0, 1, ccd1 | 1 (not set) | *高级。* 在半边带有 3D V-Cache 的 AMD 处理器上：发送工作到显卡的线程运行在何处。1：V-Cache 半边上的独立核心；ccd1：另一半上的独立核心；0：共享核心。 | 未测量。 |
| `VICTORY_SUBMIT_CORE_ALONE` | 1 = on | off (not set) | *高级。* 在其他 6 核及以上、每核心两线程的 CPU 上：为发送工作到显卡的线程预留一整个核心。目前尚未看出收益（在一台 Ryzen 笔记本上处于波动范围内）。 | 未测出收益。 |
| `VICTORY_SUBMIT_DEPTH` | 数值（1 或以上） | 64 | *高级。* 游戏递交一次提交时，队列中可等待的提交数量；约为游戏两帧的工作量。 | 未测量。 |
| `VICTORY_SUBMIT_PRIORITY` | -2 到 2（Windows 线程优先级） | above normal；该线程拥有独立核心时为 highest | *高级。* 发送工作到显卡的线程的 Windows 优先级。 | 未测量。 |
| `VICTORY_SUBMIT_SPLIT` | 1 = on | off (not set) | *高级。* 提交的准备与发送由两个线程完成，使下一次提交在本次发送期间完成准备。仅在 relay 处于 stage 2、VICTORY_RELAY_COPY=1 且 VICTORY_SEND_OWN 开启时生效。 | 在另一个本分支中更快（每帧约 1.7 ms）；此处未测量。 |
| `VICTORY_SYNC_FINE` | 0, 1 | victory.exe 中为 1 (on)，其他为 off | *高级。* 描述符记录更新拆成更小的任务交给辅助线程，使提交等待它们的时间更短。 | 更快（CPU 等待更少）。 |
| `VICTORY_SYNC_IN_PLACE` | 0, 1 | victory.exe 中为 1 (on)，其他为 off | *高级。* 变更的描述符记录在原处读取并比较，而非先经内核拷贝再比较。 | 更快（CPU 占用更低）。 |
| `VICTORY_TABLE_SAME` | 1 = on | victory.exe 中为 1 (on)，其他为 off | *高级。* 游戏描述符表中自上次读取以来未发生变化的条目保持原样，而非每次绘制都重新遍历。仅在排查问题时改动此项。 | 更快（每次绘制的 CPU 工作量更低）。 |
| `VICTORY_TEAM_FAST` | 1 = on | off (not set) | *高级。* 仅等待显卡先前工作的填充由辅助线程完成，由显卡等待这些填充，而非游戏线程等待。需要 relay 处于 stage 2 且 VICTORY_RELAY_COPY=1。此后某次填充可能提前一帧读到某个值。 | CPU 等待更少；未测量。 |
| `VICTORY_THIN` | 1 = on | victory.exe 中为 1 (on)，其他为 off | *高级。* 游戏的绘制调用在本程序自己的线程上录制并翻译。帧生成需要此项或 ASYNC SUBMIT。也见于 F1：ADVANCED > THIN LISTS。 | 通常更快。 |
| `VICTORY_THIN_BAKE` | 0, 1, 2 | 2 | *高级。* 如何翻译把装饰烘焙到角色上的列表：1 和 2 随游戏调用按顺序翻译。若为 0，整段场景的衣物上可能被烘焙进彩色噪点块。 | 未测量。 |
| `VICTORY_THIN_COALESCE` | 1 = on | off (not set) | *高级。* 紧随自身重复的状态调用从录制列表中省略。 | 未测量。 |
| `VICTORY_THIN_THREADS` | 线程数（1 到 32） | 逻辑处理器的一半，2 到 8 | *高级。* 开启 THIN LISTS 时，用多少个线程翻译游戏的绘制调用。 | 未测量；线程过多会挤占 8 线程 CPU。 |
| `VICTORY_UAV_FOLD` | 1 = on | victory.exe 中为 1 (on)，其他为 off | *高级。* 单次游戏调用所要求的多次 GPU 等待合并为一次；若自上次完整等待以来没有任何写入操作运行，则省略等待。 | 更快（GPU 等待更少）。 |
| `VICTORY_VIEW_BYTES` | 0 = off | on (not set) | *高级。* 与其拷贝元素不对齐的缓冲区视图，会获得一份自己的字节拷贝。0 则将其留空。 | 没有值得一提的影响；0 可能破坏画面。 |
| `VICTORY_VIEW_COPY` | 0 = off | on (not set) | *高级。* 描述符在专用位置创建后整体拷贝到位，使显卡不会读到只写了一半的描述符。若就地创建，曾导致设备丢失（崩溃）。 | 没有值得一提的影响；0 有崩溃风险。 |
| `VICTORY_VIEW_EXTENT` | 0 = off | on (not set) | *高级。* 缓冲区视图在其槽位所指向的那份确切拷贝中更新到最新。 | 没有值得一提的影响。 |
| `VICTORY_VIEW_INLINE` | 0 = off | on (not set) | *高级。* 常量缓冲区视图和放置内存的视图整体存储在各自记录中，而非作为表条目存储。 | CPU 占用更低；未测量。 |
| `VICTORY_VIEW_THREADS` | 线程数（1 到 16） | 视图 4 个，记录 6 个 | *高级。* 用多少个线程为显卡创建描述符（纹理视图与缓冲区视图）。 | 未测量。 |
| `VICTORY_WAIT_ASK` | 1 = on | off (not set) | *高级。* 在检查游戏等待的值之前，像以前一样先询问 Windows 该内存是否存在。这占用了提交线程大量时间。 | 更慢（CPU 占用更高）。 |
| `VICTORY_WAIT_FORCE` | 0 = off | on (not set) | *高级。* 每帧呈现时，运行所有仍被游戏等待挡住的工作。0 保持挂起，用于测试；此后若某个等待永远无法满足，游戏会彻底卡死。 | 没有值得一提的影响；0 可能使游戏挂起。 |
| `VICTORY_WAIT_SHARE` | 1 = on | victory.exe 中为 1 (on)，其他为 off | *高级。* 若游戏的某次完整 GPU 等待，其前一次调用也是完整等待、中间只有绑定操作，则省略这次等待。仅在 THIN LISTS 下生效。 | 更快（GPU 等待更少）。 |
| `VICTORY_WAIT_SPIN` | 微秒数（0 到 2000） | 0 (off) | *高级。* 帧所等待的线程保持醒着等待其辅助线程，持续该时长，而非休眠，因为唤醒需要 50 微秒或更久。 | 每帧可省几 ms；CPU 占用更高。 |

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_ASYNC_QUEUE` | plan | off (not set) | 仅做规划：记录游戏有多少工作可以放到主线之外的第二条（计算）队列上。运行方式没有任何变化；不会真正建立第二条队列。 |

</details>

<details><summary><b>Copies and buffers</b>（回传与缓冲区，126 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_AHEAD_GAP_KB` | KB 数 | 8192 KB (8 MB) | *高级。* 程序向 Windows 查询游戏哪些内存被写入时，间距小于此值的多个范围合并为一次查询。仅在测试时改动。 | 未测量（一次测试中 512 KB 的帧率相同）。 |
| `VICTORY_ASK_EARLY` | 毫秒数（未填数字：2） | off（未设置） | *高级。* 辅助线程在两次提交之间分批向 Windows 查询游戏哪些内存被写入，使每次提交待查询的内容更少。默认关闭，因为一次测试中提交自身的查询并未变得更省。 | 未测得收益。 |
| `VICTORY_ASK_FIRST` | 1 = on | off（未设置） | *高级。* 开启 VICTORY_ASK_ONCE 时：一次提交向 Windows 查询已写内存的工作，在提交一开始就在独立线程上启动，与其其他准备工作并行，而不是稍后在帧等待的线程上进行。 | 未测量。 |
| `VICTORY_ASK_HOLD_ALL` | 1 = 旧方式 | off（未设置：每次查询只占用自身页面） | *高级。* 1 使每次已写内存检查占用全部内存，不同线程上的检查彼此等待，与旧版本相同。 | 1 更慢（CPU 等待更多）。 |
| `VICTORY_ASK_ONCE` | 0 = off | on（未设置） | *高级。* 每次提交在开始时只向 Windows 查询一次游戏哪些内存发生变化，而不是每组副本查询一次（以前每帧 2,644 次）。0 按旧方式逐范围查询。 | 开启更快（CPU 占用更少）：开启它的那次运行中，每帧 375-450 ms，而关闭时为 573-647 ms。 |
| `VICTORY_BUFFERS_AHEAD` | 缓冲区数（最多 16384） | 4096（内存不足 24 GB 的 PC 上为 512） | *高级。* 预先创建多少个缓冲区，供游戏缓冲区取用。内存较少的 PC 上数量更少，因为这些备用缓冲区会占满 Windows 允许显卡共享的内存。 | 数量越大占用内存越多；数量更少时缓冲区耗尽可能造成等待。 |
| `VICTORY_BUFFER_POOL` | 0、1 | 内存 24 GB 及以上时 on，以下为 off | *高级。* 不超过一定尺寸的上传缓冲区与共享缓冲区从 64 MB 大块中切分，而非各自单独创建（每个约 1 ms，Windows 分页时最高 22 ms）。内存不足 24 GB 的 PC 上关闭，因为大块会占满显卡可共享的内存。1 还会在缓冲区释放 100 ms 后复用它。 | 开启更快（CPU 等待更少）；占用更多内存。 |
| `VICTORY_CARD_ALL` | 0、1 | victory.exe 中为 1 (on)，其余为 off | *高级。* 游戏每个缓冲区的副本无论多小都保留一份副侧，使准备某次提交时，不会改动已送往显卡、仍在被读取的工作。 | 更快：这是把原生 1440p 基准测试从 15.7 提升到 17.4-18.4 fps 的一组设置之一。 |
| `VICTORY_CARD_BATCH` | 0 = off | on（未设置） | *高级。* 对显卡上某缓冲区副本的多轮哈希与比较合并为一批发送，而不是每个范围单独一遍。 | 未测量。 |
| `VICTORY_CARD_BUFFERS` | 0 = off | on（未设置） | *高级。* 游戏大缓冲区的副本存放在显卡自身显存中，而非显卡经总线读取的 PC 内存。每次提交前上传变更，并在显卡上查出着色器写入的内容。0 把所有副本保留在 PC 内存。需要重启生效。 | 开启后 GPU 上快得多（某条列表从 50.5 到 4.5 ms）；占用更多显存。 |
| `VICTORY_CARD_BUFFERS_MIN_KB` | KB 数（F1：64、1024） | victory.exe 中为 64 KB | *高级。* 副本送入显卡显存、变更在显卡上而非 CPU 上检查的最小游戏缓冲区尺寸。64 覆盖所有游戏缓冲区。覆盖 VICTORY_CARD_BUFFERS_MIN_MB。另见 F1：ADVANCED > CARD COMPARES FROM (KB)。 | 64 占用 CPU 更少，显存略增。 |
| `VICTORY_CARD_BUFFERS_MIN_MB` | MB 数 | 显存 12 GB 及以下显卡为 0.5 MB，以上为 1 MB（VICTORY_CARD_BUFFERS_MIN_KB 在 victory.exe 中为 64 KB，覆盖此项） | *高级。* 副本送入显卡显存的最小游戏缓冲区尺寸（以 MB 计）。绝不低于 0.5 MB。 | 取值越低，CPU 占用越少，显存占用越多。 |
| `VICTORY_CARD_FORWARD` | 1 = on | off（未设置） | *高级。* 已在显卡上完成、但尚未回传游戏内存的副本，直接在显卡上转交给另一份需要它的副本，使下一次提交不必等待它。 | 未测量。 |
| `VICTORY_CARD_HASH_LEN` | 0 = 整个缓冲区 | on（未设置） | *高级。* 显卡对小缓冲区副本的变更检查只覆盖缓冲区自身字节，不含补齐到 64 KB 的填充。0 检查整个补齐后的缓冲区。 | 未测量。 |
| `VICTORY_CARD_REHASH_RUNS` | 0、1 | victory.exe 中为 1 (on)，其余为 off | *高级。* 变更上传到显卡上的缓冲区副本后，需复查的块按相邻块成批哈希，一遍完成，而不是每个已发送范围一遍（一次运行中每帧 514 遍）。 | GPU 遍数更少。 |
| `VICTORY_CBV_ONCE` | 1 = on | off（未设置） | *高级。* 指向相同字节的常量视图共享一份副本，而不是各自单独创建。 | 未测量。 |
| `VICTORY_COPIES_IN_PLACE` | 0 = off | on（未设置） | *高级。* 游戏的缓冲区副本按其在列表中的位置、以游戏记录的顺序在显卡上完成。0 按旧方式在提交时于 CPU 上全部完成，顺序与游戏不同。 | 未测量。 |
| `VICTORY_COPY_ASK` | 1 = on | off（未设置） | *高级。* 复制进游戏内存之前，先检查目标内存是否存在，不存在则跳过本次复制。 | 未测量。 |
| `VICTORY_COPY_BESIDE` | 1 = on | off（未设置） | *高级。* 接管游戏自身的内存复制函数，使写入受监控内存时绕过守卫，不必每次都触发一次异常并改一次保护（一次运行中每帧 590 次异常）。 | 未测量。 |
| `VICTORY_DECLARE_ONCE` | 0 = off | on（未设置） | *高级。* 某列表着色器写入的内存，在该列表下次写入游戏内存之前只声明一次，而不是每帧声明数千次。 | 未测量。 |
| `VICTORY_DIRECT_WRITES` | 0 = off | on（未设置） | *高级。* 着色器写入的内容通过直接的 Windows 调用写回游戏内存，而非较慢的调用方式（每块约 2 ms，每帧 1.2-1.9 s）。 | 开启后快得多。 |
| `VICTORY_EXACT_BACK` | 0 = off | on（未设置） | *高级。* 着色器写入的内容按变更字节的连续段写回游戏内存，而不是从第一个变更字节到最后一个变更字节的整段写回。 | 未测量。 |
| `VICTORY_FAULT_ASK` | 1 = 旧方式 | off（未设置） | *高级。* 1：按旧方式，对受监控游戏内存的写入异常先向 Windows 查询该地址是否可写，再重试。 | 未测量。 |
| `VICTORY_FAULT_UNLOCKED` | 0 = off | on（未设置） | *高级。* 对受监控游戏内存的写入异常在打开块时不加共享锁。加锁情况下，异常处理程序的 281 ms 中有 252 ms 花在等待这把锁上。 | 开启更快（CPU 等待更少）。 |
| `VICTORY_FILL_TITLE` | 1 = on | off（未设置） | *高级。* 对游戏自身此后写入内存的小型填充与复制，不必等待此前的 GPU 工作即可继续。在 130 ms 的一帧中，该等待约占 30 ms。风险：着色器确实写入该处的值可能被读成写入前的旧值。 | 可能更快；可能显示错误数据。 |
| `VICTORY_FLUSH_SIFT` | 0 = off | on（未设置） | *高级。* 同时刷新的内存数量极多时，先在各线程上筛掉已知不复制任何内容的项，再就其余项向 Windows 查询。0 按旧方式对全部项查询。 | 未测量。 |
| `VICTORY_FORWARD_PLACED` | 1 = on | off（未设置） | *高级。* 只读取同一次提交中更早副本所放字节的填充，直接取用这些字节，而不是等待可能写入该副本目标的 GPU 工作。 | 未测量。 |
| `VICTORY_FRONT_SIFT` | 0 = off | on（未设置） | *高级。* 一次提交之前有待刷新的内存数量极多时，先在各线程上筛掉已知不复制任何内容的项，再就其余项向 Windows 查询。 | 未测量。 |
| `VICTORY_GPU_RO_SKIP` | 0 = off | on（未设置） | *高级。* 着色器只读的内存范围不计入着色器声明的写入范围，因此不检查其变更。 | 未测量。 |
| `VICTORY_GUARD_ASK` | 1 = on | off（未设置） | *高级。* 1 总是向 Windows 查询受监控内存是否为已映射视图，而不是信任程序已掌握的信息。 | 未测量。 |
| `VICTORY_GUARD_HOLES` | 0 = 旧方式 | on（未设置） | *高级。* 起始部分当前未映射的内存范围仍受监控，以其中已存在的第一段为准判定。0 只看首个地址；那样此类范围每次刷新都会整段复制（一次运行中每帧 570 MB）。 | 0 慢得多。 |
| `VICTORY_GUARD_HOT` | 毫秒数 | off（未设置） | *高级。* 游戏反复写入的一块内存在此时长内保持解除守卫，使其每次写入都不触发异常。不会漏掉内容：解除守卫期间每次刷新都会复制它。 | 未测量。 |
| `VICTORY_GUARD_REST` | 微秒；0 = off | 3000 microseconds | *高级。* 游戏刚通过写入打开的块在此时长内保持开放，之后再重新加守卫，因为游戏通常还会继续写入它。 | 未测量。 |
| `VICTORY_HEAP_HOOKS` | 1 = on | off（未设置） | *高级。* 游戏载入时挂钩其对描述符堆的写入，使每次写入都标明改动了哪些槽位，而不是监控整个堆并逐块比较。 | 未测量。 |
| `VICTORY_INPLACE` | 0、1、2、3（0 = off） | 0 (off) | *高级。* 允许显卡直接使用游戏的部分内存，而不是为其保留副本：1 用于缓冲区之外的内存，2 连缓冲区一并使用，3 及以上仅在副本原本会位于系统内存时使用。实验性；不要把 2 与中转机制（默认开启）同时使用。 | 未测量；所用页面会锁定在内存中（上限为 VICTORY_INPLACE_MB）。 |
| `VICTORY_INPLACE_MB` | MB 数 | 4096 MB（仅在使用 VICTORY_INPLACE 时） | *高级。* 配合 VICTORY_INPLACE，就地使用的游戏内存同时占用上限。就地使用内存会将其锁定在内存中，包括游戏从未触碰的部分。 | 取值越高，内存占用可能越多。 |
| `VICTORY_INPLACE_VIEW` | 0、1、2（0 = off） | 0 (off) | *高级。* 允许显卡在副本原本会位于系统内存时直接使用游戏的已映射页内存：1 用于缓冲区之外的内存，2 连缓冲区一并使用。实验性。 | 未测量。 |
| `VICTORY_JOIN_COPIES` | 0、1（1 = on） | victory.exe 中为 1，其余为 off | *高级。* 游戏连续相邻的小型缓冲区副本合并为一次完成，使相同字节以少得多的 Windows 调用完成搬运。 | 更快（CPU 占用更少）：每帧最多减少约 14,000 次系统调用。 |
| `VICTORY_KEEP_SNAPSHOTS` | 0、1（1 = on） | off（未设置） | *高级。* 在两次提交之间保留每个缓冲区副本写入前的快照，只重新获取发生变化的部分，以少得多的复制量查出着色器写入的内容。默认关闭，因为一次未被观察到的着色器写入之后可能覆盖更新的游戏数据。 | 可节省大量 CPU 复制（不开时每帧超过 1 GB）；占用内存（VICTORY_KEEP_SNAPSHOTS_MB）。默认不开启。 |
| `VICTORY_KEEP_SNAPSHOTS_MB` | MB 数 | 256 MB（仅在使用 VICTORY_KEEP_SNAPSHOTS 时） | *高级。* VICTORY_KEEP_SNAPSHOTS 保留的快照最多可占用的内存。768 曾在 27 秒内把一台 PC 内存耗尽。 | 取值越高，内存占用越多。 |
| `VICTORY_KNOWN_HOLES` | 0、1（0 = off） | 1 (on) | *高级。* 记住游戏内存中哪些区域已保留但未映射，而不是每次程序检查变更时都向 Windows 逐一查询。 | 更快（CPU 占用更少）：不开时，所有线程合计每帧约有 111 ms 花在等待上。 |
| `VICTORY_LAND` | 0、1（0 = off） | 1 (on) | *高级。* 显卡着色器写入的内容在少数线程上一遍合并回游戏内存。0 按旧方式在单线程上逐块合并。 | 更快（CPU 占用更少）：此前落地在 104 ms 的一帧中占 58 到 60 ms。 |
| `VICTORY_LAND_ANYTIME` | 0、1（0 = off） | 1 (on) | *高级。* 即使游戏正在映射内存（世界流式载入时几乎一直如此），着色器结果也通过程序自身的内存视图写回。0 则在此时通过游戏地址写回。 | 更快：不开时一帧从 105 ms 升到 140 ms。 |
| `VICTORY_LAND_BEFORE_REMAP` | 0、1（0 = off） | 1 (on) | *高级。* 游戏把不同内存页映射到某地址之前，先完成仍在写入该处的 GPU 工作，使其结果落到正确的页面上。0 关闭此项，用于测试其影响。 | 未测量。 |
| `VICTORY_LAND_BESIDE` | 0、1（0 = off） | 1 (on) | *高级。* 游戏已映射页的着色器结果通过程序自身对这些页面的视图写回，使变更监控程序无需更改内存保护。 | 更快（CPU 占用更少）；未单独测量。 |
| `VICTORY_LAND_CAPTURE` | 0、1（1 = on） | off（未设置） | *高级。* 显卡检查一次提交的着色器写入内容时，同时抓取发生变更的块，免去第二次从显卡取回。仅在中转机制开启时可用。 | 旨在减少 CPU 等待（一次运行中，57 ms 的一帧有 18 ms 在等待取回）；默认不开启。 |
| `VICTORY_LAND_CAPTURE_MB` | MB 数（4 到 2048） | 128 MB（仅在使用 VICTORY_LAND_CAPTURE 时） | *高级。* VICTORY_LAND_CAPTURE 抓取内容所用缓冲区的大小；放不下的块按旧方式取回。 | 取值越高，显存占用越多。 |
| `VICTORY_LAND_ECHO` | 0 = off | on（未设置） | *高级。* 着色器写入且已回传游戏内存的内容，不会被当作游戏写入再次上传显卡。0 按旧方式再次上传。 | 开启更快（总线复制更少）。 |
| `VICTORY_LAND_SKIP` | 0、1（1 = on） | off（未设置） | *高级。* 回传着色器结果时，排除此前取回时已持有且未变化的块。无论开关如何，日志中都会计入数量。 | 未测量。 |
| `VICTORY_LAND_TAKEN` | 0、1（0 = off） | 1 (on) | *高级。* 着色器结果回传后，对应副本被标记为最新，使下一次刷新不会再次复制并上传同样的 64 KB。0 按旧方式重新发送。 | 更快：每帧减少约 900 个块的复制与上传。 |
| `VICTORY_LAND_THREADS` | 线程数（1 到 16） | CPU 线程数的四分之一，1 到 4 | *高级。* 用多少个线程把着色器结果复制回游戏内存（VICTORY_LAND）。 | 未测量。 |
| `VICTORY_LAZY_COMPARE_MB` | MB 数（0 = off） | victory.exe 中为 64 MB，其余为 off | *高级。* 对于显存中不小于此尺寸的缓冲区副本，显卡在每次提交后只检查最近写入的块加上一轮滚动扫描，而非逐块检查，以查出着色器写入的内容。 | 更快（GPU 占用更少）：仅大型常量堆每帧就有约 2.2 GB 的读取。 |
| `VICTORY_LAZY_HOT` | 检查次数 | 64 | *高级。* 配合 VICTORY_LAZY_COMPARE_MB：被发现写入的块在转交扫描之前，连续多少次检查中每次仍被检查。 | 未测量。 |
| `VICTORY_LAZY_NARROW` | 0、1（1 = on） | victory.exe 中为 1，其余为 off | *高级。* 配合 VICTORY_LAZY_COMPARE_MB：大缓冲区中只有最近写入的部分被视为可能被在途 GPU 工作写入，其余部分的读取无需等待。 | 更快（CPU 占用更少）：每帧规划时间约省 5.5 ms。 |
| `VICTORY_LAZY_SWEEP` | 块数 | 128 | *高级。* 配合 VICTORY_LAZY_COMPARE_MB：每次检查轮流扫描多少个被跳过的块，使新写入在一轮扫描内被发现。 | 未测量。 |
| `VICTORY_LIGHT_REFRESH` | 0、1（0 = off） | 1 (on) | *高级。* 刷新副本之前检查游戏哪些内存发生变化的更快方式：未变化的内存无需再次向 Windows 查询即可确认。0 使用旧方式。其他若干设置依赖此项。 | 更快（CPU 占用更少）：旧方式所有线程合计每帧约 94 ms，且大多在等待。 |
| `VICTORY_MEMORY_OWNED` | 0、1（0 = off） | 1 (on) | *高级。* 程序自行上报写入的自有内存，不再经 Windows 写入监控重复查询。0 按旧方式向 Windows 查询。 | 未测量。 |
| `VICTORY_NEW_BATCH` | 0、1（1 = on） | off（未设置） | *高级。* 一批副本同时刷新时，变更记录为它们统一读取一次，而不是每个副本各读一次。 | 未测量。 |
| `VICTORY_OPEN_ONE_VIEW` | 0、1（0 = off） | 1 (on) | *高级。* 游戏写入在多个地址映射的内存时，只打开实际写入经过的那个地址供写入，而不是全部打开。0 按旧方式全部打开。 | 更快（CPU 占用更少）：此前每帧 586 次写入陷阱打开了 880 个块。 |
| `VICTORY_PAGE_PARTS` | 0、1（0 = off） | 1 (on) | *高级。* 刷新时只复制页面中 Windows 报告已写入的 4 KB 部分，而不是其周围整个 64 KB。0 按旧方式复制整个 64 KB。 | 更快：复制与上传更少（每帧 114 MB 中大部分是此类填充）。 |
| `VICTORY_PAGE_WRITES` | 0、1、guards、slots、all | guards（未设置） | *高级。* 游戏内存经变更监控程序看不到的路径写入时（如流式载入）的处理方式：guards 将其下的副本标记为已变更，slots 将按索引选取的纹理标记为待上传，1 两者都做，all 还包含普通读取，0 只计数。 | slots 与 all 可能冲爆纹理队列；未测量。 |
| `VICTORY_PICKED_MB` | MB 数 | 32 MB | *高级。* 配合 VICTORY_PICKED_WRITES：每帧轮流检查着色器可能经其自行选取的视图写入的缓冲区额度（MB）。 | 取值越高，每帧检查越多（GPU 工作越多）。 |
| `VICTORY_PICKED_WRITES` | 0、1、2 | 0 (off) | *高级。* 查找着色器经其自行选取的视图写入的缓冲区；这类内容原本到不了游戏内存，会被旧字节覆盖。1 保护查找到的内容不被覆盖；2 还将其回传给游戏。 | 未测量。 |
| `VICTORY_PLACED_CONSTANTS` | 0、1（0 = off） | 1 (on) | *高级。* 绘制列表在同列表更早的缓冲区副本之后随即读取的小型数据，在显卡上做快照，使其看到该副本写入的内容。仅在缓冲区副本于显卡上完成时可用（VICTORY_COPIES_IN_PLACE，默认开启）。 | 未测量。 |
| `VICTORY_PORT_CBV_PLACE` | 0、1（0 = off） | 1 (on，仅在 VICTORY_PORT_CONSTANTS=1 时有效) | *高级。* 常量堆就地使用时，其中的小型数据缓冲区按其所在位置直接提供给显卡，而非复制。 | 未测量。 |
| `VICTORY_PORT_CONSTANTS` | 0、1（1 = on） | off（未设置） | *高级。* 游戏的小型图形堆由显卡直接按其内存位置使用，而非使用副本。实验项。另见 F1：ADVANCED > CONSTANTS HEAP IN PLACE。 | 一次测试中测得慢得多（2.6 到 3.3 fps，关闭时为 18.5 到 18.9 fps：显卡经总线读取它）。画面异常时请关闭。 |
| `VICTORY_QUICK_FIND` | 0、1（0 = off） | 1 (on) | *高级。* 每个绘制线程记住上一次“某地址属于哪个缓冲区副本”的答案，而不是每次都搜索共享列表。 | 更快：该搜索曾占绘制线程时间的 7%。 |
| `VICTORY_RANGE_LOCK` | 0、1（1 = on） | off（未设置） | *高级。* 读取游戏内存时，只等待触及相同地址的内存重映射，而不是等待每次重映射。世界流式载入期间，重映射大多时候都在发生。 | 旨在减少等待（另一个分支中场景切换时，各线程合计每帧最高 550 ms）；默认不开启。 |
| `VICTORY_RANGE_MEMO` | 0、1（0 = off） | 1 (on) | *高级。* 每个缓冲区副本记住更多已整体取用过的范围，使再次请求的范围不必重复读取。0 只记住最后一个与最长的范围。 | 更快：不开时，每帧约有 60 MB 被从游戏内存重复读取。 |
| `VICTORY_READBACK_POOL` | 0、1（0 = off） | 1 (on) | *高级。* 用于从显卡读回纹理的缓冲区（船只浮于其上的水面高度、曝光读数）放入池中并保持映射，而非每次新建。 | 未测量；0 用于对比。 |
| `VICTORY_READ_BACK_POOL` | 0、1（1 = on） | off（未设置） | *高级。* 游戏纹理到缓冲区副本所用的读回缓冲区从池中复用，而非每次新建。 | 每帧省去几个缓冲区创建；未测量。 |
| `VICTORY_REFRESH_AHEAD` | 0、1（0 = off） | 1 (on) | *高级。* 一次提交的着色器写入的缓冲区副本，在其各步骤之前于多个线程上一并更新，而不是逐一更新。 | 更快：此前每帧 580 个副本在单线程上耗时 3.4 到 6.5 ms。 |
| `VICTORY_REFRESH_FRONT` | 0、1（1 = on） | victory.exe 中为 on（VICTORY_JOIN_PARTS=8 需要）；其余为 off | *高级。* 一次提交刷新的全部内容在其各步骤之前一次性更新，而不是在步骤需要时分批更新。 | 单独使用无收益（不开时每帧刷新 17.1 ms，开启时 18.3 ms）；合并分块功能需要此项。 |
| `VICTORY_REFUSED_KEEP` | 0、1（0 = off） | 1 (on) | *高级。* Windows 拒绝上报变更的内存范围，在一段时间内不再重复查询。0 按旧方式每次都查询。 | CPU 占用更少；未测量。 |
| `VICTORY_ROOT_TAILS` | 1 = on | off（未设置） | *高级。* 在同一条列表内，已为此前某次绘制更新过的缓冲区副本，后续读取相同部分的绘制不再重复更新。 | CPU 占用更少；未测量。 |
| `VICTORY_ROOT_UAV_MB` | MB 数 | 无上限（未设置） | *高级。* 着色器写入某缓冲区而未声明尺寸时，限制需更新并回传的缓冲区大小。不设上限则覆盖缓冲区其余部分。 | 未测量；上限过低可能破坏画面。 |
| `VICTORY_ROOT_VIEW_MB` | MB 数 | 无上限（未设置） | *高级。* 着色器读取某缓冲区而未声明尺寸时，限制保持更新的缓冲区大小。1 MB 的上限曾导致模型没有身体、三角形炸开。 | 未测量；上限过低会破坏画面。 |
| `VICTORY_SAFE_COPY` | 0 = off | on（未设置） | *高级。* 游戏内存与程序自有内存之间的复制直接完成，并对缺页做防护，而非通过 Windows 内核调用。0 回到内核复制方式。 | 更快（CPU 占用大幅减少）；0 更慢。 |
| `VICTORY_SCRATCH_ANY_SIZE` | 0 = off | on（未设置） | *高级。* 命令列表的第一个小型暂存缓冲区可复用保留的 4 MB 缓冲区，而非按其自身尺寸新建。 | CPU 占用更少。 |
| `VICTORY_SCRATCH_AT_LANDING` | 0 = off | on（未设置） | *高级。* 暂存缓冲区在其工作于显卡上运行完毕后即归还共享池，而不等到列表重置。 | 内存占用更少。 |
| `VICTORY_SCRATCH_POOL` | 0 = off | on（未设置） | *高级。* 各命令列表通过一个池共享 4 MB 暂存缓冲区，而非各自保留。以前每帧约创建并释放 57 个此类缓冲区。 | 更快（CPU 占用更少），内存占用更少。 |
| `VICTORY_SCRATCH_SHARED` | 0 = off | on（未设置） | *高级。* 暂存内存采用显卡可自行填充的类型，使 CPU 填充小型常量缓冲区之前不必等待显卡。0 使用普通上传内存，并让 CPU 等待。 | 更快（CPU 等待更少）。 |
| `VICTORY_SCRATCH_WB` | 0、1 | NVIDIA 显卡为 on，其余为 off（未设置） | *高级。* 池中暂存缓冲区使用 CPU 缓存内存，而非写合并内存。独立 NVIDIA 显卡默认开启。 | 未测量。 |
| `VICTORY_SEND_BAR` | 1 = on | off（未设置） | *高级。* 送往显卡的工作经总线直接写入显卡显存。节省显卡时间，但提交线程开销更大；在一台 16 GB 的 PC 上代价为 7-8%。 | 多数测试中更慢（CPU 占用更高）。 |
| `VICTORY_SEND_BESIDE` | 1 = on | off（未设置） | *高级。* 提交的大块内容在辅助线程上复制，同时主线程记录发送它们的列表。 | 未测量。 |
| `VICTORY_SEND_CHANGED` | 1 = on | off（未设置） | *高级。* 只把游戏改动的确切字发送到缓冲区的显卡副本，而非整个 64 KB 页面。默认关闭：一次测试运行中丢失了房间的间接光照，并随之出现几何体炸开。 | 发送数据更少；一次测试中破坏了画面。 |
| `VICTORY_SEND_KEEP_SECONDS` | 秒数（0 到 600） | 10 | *高级。* 程序记住近期发送内存占用量的时长，以便在内存紧张时为最近最忙的帧保留足够内存。0 进一步缩减。 | 取值越高保留内存越多；取值越低可能导致重新分配。 |
| `VICTORY_SEND_OWN` | 0 = off | on（未设置） | *高级。* 每次提交送往显卡的数据按提交准备时的状态取用，使后续帧的数据不会混入。0 回到旧方式。 | 未测量；0 可能显示错误数值。 |
| `VICTORY_SEND_WB` | 1 = on | off（未设置） | *高级。* 发送缓冲区使用 CPU 缓存内存，而非写合并上传内存。默认关闭，因为大型缓存缓冲区可能把其他数据挤出 CPU 缓存。 | 未测量。 |
| `VICTORY_SMALL_COPY` | 字节数（0 = 全部使用同一方法） | 1024 bytes | *高级。* 小于此尺寸的复制采用对小块更快的方法。 | 更快（CPU 占用更少）。 |
| `VICTORY_SNAPSHOT_POOL` | 缓冲区数 | 1024 | *高级。* 保留多少个快照缓冲区供复用。只保留 8 个时，获取新内存占提交线程 11% 的时间。 | 取值越高：CPU 占用越少，内存略增。 |
| `VICTORY_SNAP_BESIDE` | 1 = on | off（未设置） | *高级。* 提交的快照在辅助线程上截取，同时主线程更新显卡上的副本。 | 未测量。 |
| `VICTORY_STORE_BESIDE` | 1 = on | off（未设置） | *高级。* 游戏写入程序监控的内存时，代为完成写入并让游戏继续运行，而不是重新打开整个块。内存保护更改次数更少，每次约 5 微秒。 | CPU 占用更少；实战中未测量。 |
| `VICTORY_TAKE_PARTS` | 0 = off | on（未设置） | *高级。* 对于此前已取用过的内存页，已知情况下只复制此后写入的部分。0 复制整个页面。 | CPU 占用更少。 |
| `VICTORY_UAV_POOL` | 0 = off | on（未设置） | *高级。* 各命令列表通过一个池共享显卡上的暂存缓冲区，而非新建。 | CPU 占用更少；0 用于对比。 |
| `VICTORY_UNDER_THREADS` | 线程数（1 到 16） | 6 | *高级。* 用多少个线程把游戏较新的字节合并到显卡写入内容之下。 | 未测量。 |
| `VICTORY_UNDER_WIDE` | 0 = off | on（未设置） | *高级。* 合并着色器与游戏双方写入内容时所比较的页面，在多个线程上检查，而不仅由发送工作的线程检查。 | 开启更快（发送线程耗时更少）。 |
| `VICTORY_UNDER_WORDS` | 0 = off | on（未设置） | *高级。* 填入显卡写入内容之下的游戏字节按整字发送，而非按字节段发送。按字节发送时，一次提交在一帧中可能等待 4 到 14 ms。 | 更快。 |
| `VICTORY_UNIFIED_ALIAS` | 0 = off | on（未设置） | *高级。* 配合 VICTORY_UNIFIED_BACK：其他副本同样持有的小型缓冲区块仍回传到游戏内存。这些块携带蒙皮所用的数据。 | 无值得一提的影响；0 可能破坏脸部。 |
| `VICTORY_UNIFIED_ALIAS_MAX` | 字节数 | 1048576 (1 MB) | *高级。* 配合 VICTORY_UNIFIED_ALIAS：小于此尺寸的副本检查是否还有其他持有者。 | 未测量。 |
| `VICTORY_UNIFIED_BACK` | all，或逗号分隔的列表：unknown、gpu-ro、wc、coherent、noncoherent、cpu-only | all（未设置） | *高级。* 哪些类型的游戏内存把着色器写入的内容回传给游戏 CPU。省略部分类型约省 1 fps，但与其他回传开关同时使用时，会在每张显卡上把脸部和头发拉到一个点；victory.exe 因此关闭。硬件光线追踪时忽略此项。 | 一次发行版中快约 1 fps；会破坏脸部。 |
| `VICTORY_UNWATCHED_FRAMES` | 帧数 | 1（每帧） | *高级。* 无法监控写入的游戏内存隔多久整段复制一次。曾设为每 120 帧一次，导致流式载入的几何体绘制出乱码、显卡停止响应。 | 取值越高，每帧省约 30 ms CPU，但会破坏画面并可能崩溃。 |
| `VICTORY_UPLOAD_LOW` | 0 = off | on（未设置） | *高级。* 游戏着色器按地址读取的上传内存放在主机 40 位着色器可寻址的低地址处。0 从常规堆取用，着色器在那里读到的是零。 | 无值得一提的影响；0 破坏光线追踪。 |
| `VICTORY_UPLOAD_POOL_MB` | MB 数（0 = 无池） | 1024 MB，内存不足 24 GB 时为 128 MB | *高级。* 为副本复用保留多少上传内存。没有池时，每个副本自建缓冲区并等待其就绪（5 分钟内等待 9.3 s）。 | 更快；取值越高占用内存越多。 |
| `VICTORY_UPLOAD_QUEUE` | 0 = off，1 = all，或 MB 数 | off（未设置） | *高级。* 缓冲区上传经显卡复制队列进行。1 发送全部上传；更大的数字表示只上传不小于该 MB 数的内容。 | 未测量。 |
| `VICTORY_VIEW_GUARD` | 0 = off | on（未设置） | *高级。* 受监控内存页的所有视图一并受监控，使经其他视图的写入也能被察觉。 | 未测量。 |
| `VICTORY_WC_BAR` | 1、2 | off（未设置） | *高级。* 写合并内存中的游戏缓冲区在显卡显存中只保留一份 CPU 可经总线写入的副本（resizable BAR），而非两份。1 遵循回传尺寸规则；2 遵循原始规则。风险与 SKIP BIG COPY-BACKS 相同。 | 内存占用更少；未测量。 |
| `VICTORY_WC_NO_BACK` | 1 = on | victory.exe 中为 1 (on)，其余为 off | *高级。* 着色器写入大型缓冲区的内容保留在显卡上，而不是每帧回传到 PC。硬件光线追踪时忽略此项。另见 F1：MEMORY > SKIP BIG COPY-BACKS。 | 更快。仅在排查画面是否缺失某部分时关闭。 |
| `VICTORY_WC_NO_BACK_MIN_BYTES` | 字节数 | 未设置（由 VICTORY_WC_NO_BACK_MIN_KB 决定） | *高级。* 与 VICTORY_WC_NO_BACK_MIN_KB 相同，但单位为字节，并取代后者。设为 1024 且与其他回传开关同时使用时，会在每张显卡上把脸部和头发拉到一个点。 | 取值越低：越快，画面损坏风险越高。 |
| `VICTORY_WC_NO_BACK_MIN_KB` | KB 数（0 = 全部） | victory.exe 中为 1024 KB，其余为 0 | *高级。* 配合 SKIP BIG COPY-BACKS：只有不小于此尺寸的缓冲区把着色器写入保留在显卡上。保留全部缓冲区时，过场动画接近黑屏（曝光等小型结果回传为旧值）。 | 取值越低：越快，画面损坏风险越高。 |
| `VICTORY_WC_NO_BACK_PC` | 1 = on | off（未设置） | *高级。* SKIP BIG COPY-BACKS 的尺寸规则也适用于保留在 PC 内存中的副本。这是把脸部和头发拉到一个点的一组设置之一。 | 更快；会破坏脸部。 |
| `VICTORY_WC_PIECES` | 1、2 | off（未设置） | *高级。* 配合 VICTORY_UNIFIED_BACK：回传尺寸规则也适用于混合缓冲区的写合并部分（2：适用于任意缓冲区）。这是把脸部和头发拉到一个点的一组设置之一。 | 更快；会破坏脸部。 |
| `VICTORY_WIDE_BACK` | 0 = off | victory.exe 中为 1 (on)，其余为 on | *高级。* 对着色器可能写入内容的快照与比较在多个线程上运行，而非单线程。一次测试中，单线程时每帧耗时 86 ms。 | 更快（每帧 CPU 时间更少）。 |
| `VICTORY_WIDE_CHUNK` | 数字（1 到 256） | 1 | *高级。* 每次分给一个辅助线程多少个缓冲区刷新任务。 | 未测量。 |
| `VICTORY_WIDE_FILLS` | 0 = off | on（逻辑处理器 4 个及以上时） | *高级。* 一次提交的小型上传填充（每帧 7,000 到 12,000 个）在多个线程上完成。 | 更快（主线程每帧约少 5 ms）。 |
| `VICTORY_WIDE_MERGE` | 1 = on | off（未设置） | *高级。* 着色器写入的内容在多个线程上合并进游戏内存。不与中转机制同时使用，而 victory.exe 运行时启用了中转机制。 | 未测量。 |
| `VICTORY_WIDE_REFRESH` | 0、1 | 逻辑处理器 4 个及以上时为 on | *高级。* 一次提交的缓冲区副本在多个线程上更新，而非单线程（单线程时每帧 45-50 ms）。 | 更快（每帧 CPU 时间更少）。 |
| `VICTORY_WIDE_SPIN` | 微秒数 | 0 (off) | *高级。* 辅助线程在每项任务结束后保持唤醒此时长，而不睡眠，占用游戏线程需要的核心。 | 可减少唤醒延迟；CPU 占用更高。 |
| `VICTORY_WIDE_THREADS` | 线程数（1 到 32） | 逻辑处理器的八分之三，2 到 8 | *高级。* 保留多少个辅助线程用于缓冲区复制与比较。 | 数量更多有助于场景载入；它们会与游戏自身线程争抢资源。 |
| `VICTORY_WINDOWS_OWN` | 1 = on | off（未设置） | *高级。* 内存窗口保留第二份副本，使在途工作读到其准备时所用的字节。 | 内存占用大幅增加（一次抓取中为 3.3 GB）。 |
| `VICTORY_WINDOW_GROW` | 1 = on | off（未设置） | *高级。* 内存窗口只覆盖所请求的内容，需要更多时再扩展。在此期间，同一窗口的各副本之间可能滞后一帧。 | 内存占用更少；未测量。 |
| `VICTORY_WINDOW_KB` | KB 数（2 的幂，64 到 4096） | 4096 KB | *高级。* 切分内存窗口所用的网格尺寸。窗口越小，越贴近实际读取的内容，但同一块内存可能落在多个窗口中。 | 可减少内存占用；未测量。 |
| `VICTORY_WINDOW_REACH_KB` | KB 数（64 的倍数，最高 4096；0 = 无） | 2048 KB | *高级。* 对于未指定长度的读取，窗口可越过其 4 MB 单元延伸多远。过短时，载具车身会把三角形绘制到原点，且没有法线或纹理坐标。 | 取值越高，内存略增。 |
| `VICTORY_WINDOW_TAILS` | 1 = on | off（未设置） | *高级。* 未指定长度的读取所用窗口从读取位置开始，而非从单元起始处开始。仅在 VICTORY_WINDOW_KB 低于 4096 时才有收益。 | 内存占用更少；未测量。 |
| `VICTORY_WINDOW_TAKE` | 1 = on | off（未设置） | *高级。* 绘制复用其单元中已有的更长窗口，而非为该单元新建窗口。 | 未测量。 |
| `VICTORY_WRITE_SKIP` | 0 = off | on（未设置） | *高级。* 着色器只能读取的缓冲区在其运行后不做快照与比较。0 对每个此类缓冲区都执行（一次测试中每帧 3.97 GB）。 | 更快（CPU 占用大幅减少）。 |

</details>

<details><summary><b>Window, display and frame pacing</b>（窗口、显示与帧节奏，27 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_ADVISOR` | 0, 1 | 0 (off) | 屏幕顶部有一行文字说明是什么拖慢了帧率（显卡、CPU，或仍在构建的着色器）以及可能的改善办法。游戏中按 F2 可开关。新版本首次启动时也会显示一分钟。F1 中也可设置：DISPLAY AND INFO > WHAT LIMITS FPS (F2)。 | 可忽略。 |
| `VICTORY_ADVISOR_FIRST` | 0 = never | on（未设置） | 每个新版本首次启动时，WHAT LIMITS FPS 那行会显示一分钟，说明游戏正在做什么。0 关闭此行为。 | 无。 |
| `VICTORY_DARK_TITLE` | auto, 1 = always dark, 0 = leave alone | auto（跟随 Windows 应用主题） | 游戏窗口标题栏的颜色。默认跟随 Windows 的浅色或深色应用主题；1 始终为深色，0 保持 Windows 原样绘制。 | 无。 |
| `VICTORY_FPS_LINE` | 0, 1 | 1 (on) | 屏幕顶部显示帧率和每帧耗时的那一行。立即生效。F1 中也可设置：DISPLAY AND INFO > FPS AT THE TOP。 | 可忽略。 |
| `VICTORY_FRAME_INTERVAL_MS` | 毫秒，0 到 1000；0 = 不等待 | 未设置（victory.exe 按 FRAME RATE CAP 控制节奏） | 帧间隔时间，替代游戏自身的设置：60 fps 为 16.667，0 为不等待。覆盖 F1 的 FRAME RATE CAP；用于设置菜单不提供的上限。 | 取值越低帧率越高；上限本身永远不会提高帧率。 |
| `VICTORY_FULLSCREEN` | 0 或未设置 = 窗口，1 = on，stretch | off（未设置） | 1 用无边框窗口铺满屏幕，保持画面比例（屏幕比例不同处留黑边）。stretch 铺满整个屏幕。Off 为可移动、可调整大小的普通窗口。F1 中也可设置：DISPLAY AND INFO > FULLSCREEN (NO BORDER)。 | 无实际差别。 |
| `VICTORY_FULLSCREEN_BARS` | 0 = off | on（未设置） | 全屏时，画面比例与屏幕不符时，两侧或上下的黑边由黑色窗口填充。0 则在该处显示桌面。 | 无。 |
| `VICTORY_FULLSCREEN_RES` | WIDTHxHEIGHT，例如 2560x1440 | 屏幕尺寸 | Windows 报告的尺寸有误时，全屏把画面适配到的屏幕尺寸。 | 无。 |
| `VICTORY_ICON` | game, 0，或 .ico / .png 文件路径 | game（游戏自带图标） | 窗口与任务栏图标：game 为安装目录中游戏自带的图标，0 为普通 Windows 图标，也可指定你自己的图片文件。 | 无。 |
| `VICTORY_KEEP_AWAKE` | 0 = off | on（未设置） | 游戏运行期间保持屏幕常亮。对 Windows 而言手柄输入不算活动，否则游戏中途显示器可能关闭。0 交由你的电源计划决定。 | 无。 |
| `VICTORY_MENU_FPS` | 1000（不设上限）, 120, 60, 30，或 1 到 1000 的任意数字 | 1000（不设上限） | F1 菜单保存的帧率上限：每秒显示的最多帧数。30 为主机运行帧率。F1 中也可设置：PICTURE > FRAME RATE CAP。 | 上限本身永远不会提高帧率；PC 始终能达到的上限可让帧节奏更平稳，显卡温度更低、噪音更小。 |
| `VICTORY_PACE` | 显示器刷新次数（0 到 64），或 auto | 0（off：帧一就绪就显示） | 每一帧恰好显示这么多次显示器刷新，用于在没有 G-SYNC 或 FreeSync 的屏幕上取得平稳节奏（240 Hz 下，8 对应 30 fps）。auto 从约 30 fps 起步，按 PC 能跟上的速度自行调整。游戏被锁定在该帧率。 | 限制帧率；节奏更平稳（一次测试中取值 8 时，94% 的帧准时呈现）。 |
| `VICTORY_PANEL` | 0, 1 | 0 (off) | 角落中的数字面板：帧时间、显卡与内存占用、被跳过或等待的内容。游戏中按 F3 显示或隐藏。F1 中也可设置：STATS PANEL > STATS PANEL (F3)。 | 可忽略。 |
| `VICTORY_TEARING` | 0 = off | on（未设置，Windows 允许时） | 帧就绪后立即呈现，而非等到下一次屏幕刷新。在 G-SYNC 或 FreeSync 屏幕上不会出现画面撕裂；其他屏幕上可能撕裂。0 则等待刷新。 | On 更快：窗口处于前台时约多 2 fps；0 把帧时间向上取整到整次刷新。 |
| `VICTORY_UI_PCT` | 百分比（50 或以上） | 按窗口高度（1080p 下为 117%，95 到 275%） | F1 菜单和 F3 统计面板的尺寸，以百分比计。 | 无。 |
| `VICTORY_WINDOW_MAX` | WIDTHxHEIGHT，例如 1920x1080 | 屏幕工作区 | 游戏窗口的最大尺寸。窗口等比缩小以适配，游戏仍按自身分辨率渲染。 | 无。 |
| `VICTORY_COMPOSER_ASIDE` | 1 = on | off（未设置） | *高级。* 把游戏两个显示图层叠加到一起的那道处理在独立线程上构建，使呈现一帧时不必等待驱动；在其就绪前只显示第一个图层。 | 未测量。 |
| `VICTORY_DISPLAY_MODE` | WxH（640x360 到 7680x4320） | 3840x2160 | *高级。* 主机向游戏报告的显示尺寸，就像其所接电视的尺寸。不是窗口尺寸。 | 未测量。 |
| `VICTORY_DISPLAY_REFRESH` | 61 到 240（Hz） | 仅 60 Hz（未设置） | *高级。* 把此刷新率加入提供给游戏的显示模式。游戏会查找 120 Hz 模式以启用 120 Hz 帧时序。 | 未测量。 |
| `VICTORY_DPI_AWARE` | 0 = off | on（未设置） | *高级。* 在高 DPI、4K 和超宽屏显示器上，让游戏看到屏幕真实像素，而非经 Windows 缩放后的尺寸。仅当窗口尺寸或位置错误时才设为 0。 | 无。 |
| `VICTORY_FOLD_FORCE_MS` | 毫秒数；0 = off | off（未设置） | *高级。* 一帧卡在尚未就绪的工作之后达到这么久（空缓存下驱动构建着色器 20-49 s），则不带该工作直接显示，以免游戏 30 秒看门狗终止游戏。该帧会缺失被跳过的绘制。 | 未测量。 |
| `VICTORY_FRAME_INTERVAL_DRAWS` | 绘制调用数（例如 500） | off（未设置） | *高级。* 设置了帧间隔（VICTORY_FRAME_INTERVAL_MS 或 FRAME RATE CAP）时，仅对绘制调用数达到这么多的帧生效；其余帧（开场动画、视频）保持游戏自身的 30 fps 节奏。500 曾消除开场动画和视频中的重复帧。 | 未测量。 |
| `VICTORY_FRAME_INTERVAL_US` | 微秒，1000 到 1000000 | victory.exe 中为 1000（不设上限）；其余为游戏自身的 33333（30 fps） | *高级。* 帧间隔时间，以此限制帧率（16667 = 60 fps，1000 = 不设上限）；游戏被告知对应的帧率。victory.exe 根据 F1 的 FRAME RATE CAP 一行设置此项。F1 中也可设置：PICTURE > FRAME RATE CAP。 | 上限本身永远不会提高帧率；PC 始终能达到的上限可让节奏更平稳，显卡温度更低。 |
| `VICTORY_PRESENT_ASIDE` | 0, 1（1 = on） | off（未设置） | *高级。* 把呈现每一帧的调用交给独立线程。NVIDIA 驱动会持有该调用，直到显卡完成该帧。 | 未测得收益：驱动等待期间一直持有锁。 |
| `VICTORY_PRESENT_QUEUE` | 0, 1（1 = on） | off（未设置） | *高级。* 窗口帧从独立的 GPU 队列呈现：每一帧先绘制到占位缓冲中，再由独立线程复制并呈现，使绘制线程不必等待驱动的呈现调用。同时开启 VICTORY_PRESENT_ASIDE。 | 未测量。 |
| `VICTORY_SUBMIT_FRAMES` | 数字（0, 1, …） | 1 | *高级。* 游戏呈现一帧时，最多还允许有多少帧在排队。1：上一帧已发出，本帧可以尚未发出；0：两帧都已发出。 | 未测量。 |
| `VICTORY_TITLE_FPS` | 0 到 1000 的数字，或 off | 未设置：与帧率上限匹配的帧率 | *高级。* 告知游戏自身的帧率，替代与帧率上限匹配的帧率。0 为游戏自身的“无上限”；off 保持游戏帧率不变，只更改帧时钟。 | 未测量。 |

</details>

<details><summary><b>Input and controls</b>（输入与控制，26 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_CONTROLS` | keyboard, gamepad, dualsense, 留空 = auto | auto（未设置） | 游戏读取哪种输入。auto 显示手柄按键提示（开启鼠标键盘时显示键盘提示）；keyboard 让游戏始终识别键盘鼠标并显示键盘提示；gamepad 与 dualsense 仅使用手柄，dualsense 直接读取 PS5 手柄。F1 中也可设置：CONTROLS > CONTROLS。 | 无。 |
| `VICTORY_DUALSENSE` | 0 = off, 1 = always, 未设置 = auto | auto（未设置） | 直接读取 PlayStation 手柄（DualSense 与 DualShock 4）。auto 仅在未连接 Xbox 式手柄时读取；1 与其他手柄同时读取；0 从不读取。 | 无。 |
| `VICTORY_GENERIC_PADS` | 0 = off | on（未设置） | 读取既非 Xbox 也非 PlayStation 的通用 USB 与蓝牙手柄（杂牌“USB Gamepad”手柄、DirectInput 模式下的罗技手柄、Switch Pro Controller）。0 忽略它们。 | 无。 |
| `VICTORY_HID_PADS` | 0 = off | on（未设置） | 读取 Stadia 手柄（USB 或蓝牙），Windows 不会将其显示为 Xbox 手柄。0 不查找此类手柄。 | 无。 |
| `VICTORY_IME_ENGLISH` | 0, 1（1 = on） | off（未设置） | 在游戏窗口中使用英文键盘布局，避免其他语言的输入法截获按键。F1 中也可设置：CONTROLS > ENGLISH KEYBOARD。 | 无。 |
| `VICTORY_MAP_DRAG_INVERT` | 1 = on | off（未设置） | 翻转用鼠标拖拽地图时地图的移动方向。 | 无。 |
| `VICTORY_MAP_DRAG_SENS` | 0.05 到 50 之间的数字 | 2.5 | 用鼠标拖拽地图时地图的移动速度（开启 MOUSE AND KEYBOARD 时）。 | 无。 |
| `VICTORY_MENU_MOUSE` | 0 = off | on（未设置） | 开启 MOUSE AND KEYBOARD 时，鼠标可在游戏自身菜单和地图中操作（指向、点击、拖拽地图）。0 关闭此行为。 | 无。 |
| `VICTORY_MENU_PAD` | 1, menu | off（未设置） | 用手柄操作 F1 菜单。1：同时按下两个摇杆（L3+R3）打开菜单，D-pad 与 A/B 可在菜单中操作。menu：手柄仅在菜单打开后于菜单内可用。设置跨重启保留。 | 无。 |
| `VICTORY_MNK` | 1 = on | off（未设置） | 使用键盘鼠标游玩，游戏中显示键盘提示。按键在 KEY BINDINGS 中设置，保存在 bindings.ini。F1 中也可设置：CONTROLS > MOUSE AND KEYBOARD。 | 无。 |
| `VICTORY_MNK_BINDINGS` | 文件路径 | %LOCALAPPDATA%\victory\bindings.ini（首次开启鼠标键盘时写入默认按键） | 保存鼠标键盘绑定与灵敏度的文件。指定另一个文件即可保留多套按键。F1 的 KEY BINDINGS 编辑此文件。F1 中也可设置：CONTROLS > KEY BINDINGS。 | 无。 |
| `VICTORY_MOUSE_CAPTURE` | 1 = on | off（未设置） | 游玩时把鼠标限制在游戏窗口内并隐藏指针。F1 中也可设置：CONTROLS > MOUSE CAPTURE。 | 无。 |
| `VICTORY_MOUSE_INVERT_Y` | 1 = on | off（未设置） | 翻转鼠标视角的上下方向。 | 无。 |
| `VICTORY_MOUSE_SENS` | 数字 | 开启 MOUSE AND KEYBOARD 时为 0.0015，其余为 0.06 | 鼠标视角速度。开启 MOUSE AND KEYBOARD 时：每计数一次鼠标的镜头转动量（0.00005 到 0.05；游戏中按 [ 和 ] 键调整）。仅开启鼠标捕获时：每移动一像素对应的右摇杆推动量。 | 无。 |
| `VICTORY_PAD_BUTTONS` | 12 个按键编号，逗号分隔（A, B, X, Y, LB, RB, LT, RT, View, Menu, LS, RS；0 表示无），外加 4 个作为按键发送的 D-pad | 未设置：该手柄厂商的布局 | 通用 USB 手柄（杂牌手柄）的按键布局。`victory pads` 会显示你的手柄发出哪些编号。若此类手柄按键错乱，可用此项调整。 | 无。 |
| `VICTORY_VEHICLE_AUTO_CENTER` | 1 = on | off（未设置） | 1 把镜头自动拉回到你驾驶的载具后方。Off 保持在你转动到的位置。游戏中按 F8 切换。F1 中也可设置：CONTROLS > VEHICLE AUTO-CENTER。 | 无。 |
| `VICTORY_WHEEL_SCROLL_INVERT` | 1 = on | off（未设置） | 翻转游戏菜单、地图缩放和选择滚轮中的鼠标滚轮方向。 | 无。 |
| `VICTORY_WHEEL_SENS` | 0.0005 到 0.1 之间的数字 | 0.008 | 开启 MOUSE AND KEYBOARD 时，鼠标在游戏选择滚轮（例如武器滚轮）中移动选择项的速度。 | 无。 |
| `VICTORY_GAMEPAD_SHIM` | 1 = on | off（未设置） | *高级。* 通过微软已安装的 GameInput 而非常规 Windows XInput 读取 Xbox 式手柄。若手柄无法被识别，可尝试此项。 | 无。 |
| `VICTORY_MOUSE_FLOOR` | 0 到 0.95 之间的数字 | 0.25 | *高级。* 鼠标代替右摇杆时（开启鼠标捕获、关闭 MOUSE AND KEYBOARD）：鼠标一旦移动，摇杆的最小推动量，使小幅移动能越过游戏的死区。 | 无。 |
| `VICTORY_MOUSE_STICK` | 0 = off | on（未设置） | *高级。* 开启鼠标捕获且关闭 MOUSE AND KEYBOARD 时，鼠标操控占位手柄的右摇杆，鼠标按键扣动扳机。0 关闭此行为。 | 无。 |
| `VICTORY_MOUSE_WARP` | 1 = on | off（未设置） | *高级。* 开启鼠标捕获（且关闭 MOUSE AND KEYBOARD）时，每次移动后把指针放回窗口中央，使转动不会停在窗口边缘。 | 无。 |
| `VICTORY_NATIVE_MOUSE` | 0 = off | on（配合 MOUSE AND KEYBOARD） | *高级。* 开启 MOUSE AND KEYBOARD 时，鼠标直接转动镜头（1:1 瞄准），而非经由占位摇杆。0 关闭此行为。 | 无。 |
| `VICTORY_ONE_PAD` | 0 = off | on（未设置） | *高级。* 游戏只看到一个始终存在的手柄，由键盘和所有真实手柄共同输入。这样可避免打开手柄时出现手柄断开提示画面，也避免同一手柄被列出两次而算作两名玩家。0 则分别显示每个手柄。 | 无。 |

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_MENU_KEY_BINDINGS` | none（非设置项） | 未设置 | F1 菜单中 KEY BINDINGS 按钮的内部名称。它不保存任何内容；按键保存在 bindings.ini。 |
| `VICTORY_PROMPTS` | none | 无效果 | 已不再使用：按键提示现在仅跟随 CONTROLS 和 MOUSE AND KEYBOARD。启动时仍会从环境变量中保留该名称。 |

</details>

<details><summary><b>Audio</b>（音频，4 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_DSP_GAIN` | 数字 | 2 | 主机音频芯片产生的混响以及场景中扬声器（电视、电话通话）的响度。若电视和通话相比其余声音过轻则调高，过响则调低。 | 无。 |
| `VICTORY_DSP_CONVOLVE` | 0 = off | on（未设置） | *高级。* 计算主机音频芯片的混响以及场景中扬声器（电视、电话通话）的声音。设为 0 时这些声音静音。仅在排查音频问题时更改。 | 关闭可节省少量 CPU；未测量。 |
| `VICTORY_XMA_PRIORITY` | -2 到 2 | 1（高于正常） | *高级。* 音频解码线程的优先级。高于正常可避免 8 核 CPU 上声音延迟和卡顿；核心数较多的 CPU 上设为 0 即正常优先级。 | 取值过低可能使核心数少的 CPU 上音频卡顿。 |

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_AUDIO_CAPTURE` | .wav 文件路径 | off（未设置） | 把游戏自身声音（48 kHz 立体声）录制到该 WAV 文件，不录制 PC 上其他任何声音。仅在带诊断功能的版本中可用。 |

</details>

<details><summary><b>Game and console behaviour</b>（游戏与主机行为，26 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_MENU_CONSOLE` | series-x, series-s | series-x | 游戏认为自己运行在哪台 Xbox 上，由 F1 菜单保存。Series X 细节更多、视距更远、纹理更大；Series S 为缩减版。F1 中也可设置：PICTURE > CONSOLE。 | Series S 对 GPU、CPU、内存和显存的负担轻得多；8 GB 显存显卡或较慢的 PC 上可使用。 |
| `VICTORY_SKIP_BINK` | 1 = 仅播放一次的影片，all = 所有影片 | off（未设置） | 跳过游戏视频。1 跳过标志动画和开场；all 还跳过循环视频（例如菜单背景），这些位置会保持黑屏。 | 无。 |
| `VICTORY_ALLOW_MODDED` | 1 = on | off（未设置） | *高级。* 允许把 1440p 画面和 DLSS/FSR 放大补丁应用到并非已知发行版本的游戏可执行文件上（例如模组修改过的副本）。不开启时，此类副本会被提示拒绝，而不打补丁。 | 无。 |
| `VICTORY_CACHE_CORES` | 1 = on | off（未设置） | *高级。* 在分两部分、其中一部分缓存更大的处理器上（例如 AMD X3D 芯片），让整个游戏都运行在大缓存部分。关闭时：在 9950X3D 上，过场动画中帧率约损失三分之一；仅一个船只场景提升约 9%。 | 该测试中多数场景更慢。 |
| `VICTORY_CLZERO_ASK` | 1 = on | off（未设置） | *高级。* 模拟主机专属 CPU 指令时，每次都向 Windows 查询内存，而非记住其回答。记住回答曾为每帧节省数秒 CPU 时间。 | 1 慢得多。 |
| `VICTORY_EFFICIENCY_MODE` | 1 = 允许 | off（未设置） | *高级。* 默认情况下，游戏窗口位于后台时（例如你在直播或使用其他窗口），Windows 不得降低游戏性能（降频、调度到慢核）。1 交由 Windows 决定。 | 1 可能使游戏在后台变慢。 |
| `VICTORY_FAST_CORES` | 0, 1, 2, 3 | 1 | *高级。* 本程序哪些线程向 Windows 请求最快的 CPU 核心：0 无；1 每帧等待的线程；2 还包括与其协作的线程；3 还包括后台工作线程。 | 未测量。 |
| `VICTORY_LATE_WAITS` | 0, 1（1 = on） | off（未设置） | *高级。* 1 恢复旧行为：游戏等待一个已经发生的事件时，会睡眠到下一次定时器节拍。 | 关闭更快：一次 730 ms 的帧中，睡眠约耗时 17 ms。 |
| `VICTORY_PATCH_CLZERO` | 0 = off | on（未设置） | *高级。* 游戏中使用主机专属 CPU 指令（clzero）的内存清零循环，首次运行时替换为普通代码，而非每次都模拟（一次测试中每秒 25,000 次）。 | 开启更快（CPU 占用更少）。 |
| `VICTORY_PATCH_SSE4A` | 1 = on | off（未设置） | *高级。* 游戏代码中两条 AMD 专属 CPU 指令首次运行时替换为普通指令，而非每次都模拟。默认关闭，因为在 Intel CPU 上它偶尔会终止运行。 | 更快（CPU 占用更少），但在 Intel 上可能崩溃。 |
| `VICTORY_PATCH_WAITS` | 0 = off | on（未设置） | *高级。* 游戏中的 AMD 专属等待指令首次运行时替换为普通 pause，而非每次都模拟。 | 开启更快（CPU 占用更少）。 |
| `VICTORY_PROCESS_PRIORITY` | normal 或 0 | 高于正常（未设置） | *高级。* 游戏以高于正常的优先级运行，避免繁忙的程序（编译、病毒扫描）使其加载线程得不到 CPU 时间。normal 保持启动时的优先级。 | 其他程序繁忙时，正常优先级可能拖慢加载（一次测试中为 40-60 s，而正常为 28-33 s）。 |
| `VICTORY_QUEUE_WAIT` | 0, 1（0 = off） | 1 (on) | *高级。* 游戏的 GPU 队列像主机上一样，等待游戏指定的信号。0 则按旧做法，每次提交一发出就立即运行。 | 未测得影响。 |
| `VICTORY_READ_BACK` | 0, 1（0 = off） | 1 (on) | *高级。* 把游戏每帧从显卡回读的小图像（例如曝光读数）复制进游戏缓冲区。0 不生成这些图像，游戏会读到一块无人写入的缓冲区。 | 未测得影响。 |
| `VICTORY_REMAP_SYNC` | 1 = on | off（未设置） | *高级。* 每次游戏的页映射操作之前，先把已排队送往显卡的全部工作发出，并等待其完成。另一个本分支曾在进入开放世界时用它应对设备丢失（崩溃）；代码注释称，若在世界入口处发生设备丢失，应首先尝试此项。 | 更慢：在该分支中，开启后游戏流式线程每帧等待最长达 41 ms。 |
| `VICTORY_SKIP_CPU_CHECK` | 1 = 跳过 | off（已检查） | *高级。* Xbox Series 游戏需要带 AVX2 的 CPU；不满足时启动会停止并提示。1 跳过该检查，例如在 CPU 模拟器下使用。 | 无。 |
| `VICTORY_STARTUP_PRIORITIES` | 秒数 | off（未设置） | *高级。* 仅在运行最初数秒加载期间提升游戏最低优先级线程；整个运行期间，所有游戏线程优先级最高不超过正常。 | 未测量。 |
| `VICTORY_STREAM_PRIORITY` | 0 = off | on（未设置） | *高级。* 游戏以低于正常优先级运行的流式线程，在映射和发送加载数据期间提升到高于正常，使模型按时流式载入。 | 开启有助于流式载入；0 可能使模型迟到。 |
| `VICTORY_THREAD_DIMENSIONS` | 0 = off | on（未设置） | *高级。* 游戏按线程划分的计算工作像主机上一样以线程形式运行。0 把计数当作分组处理，曾导致某些处理多运行达 64 次，并破坏光线追踪结构。 | 无值得一提的影响；0 更慢且不正确。 |
| `VICTORY_TITLE_AFFINITY` | fast, free, keep | fast | *高级。* 游戏线程运行的位置。fast 优先把游戏请求的核心放到你最快的核心上（对大小核 CPU 有意义）；free 交由 Windows 选择；keep 原样使用游戏请求的编号。 | fast 在混合架构 CPU 上有帮助；所有核心相同时无变化。 |
| `VICTORY_TITLE_PATCHES` | 0 = 无 | on（已应用） | *高级。* 在已知版本上，未使用 DLSS 或帧生成时，打补丁使 Series S 上保留游戏自带放大器而非 FSR 4（更快）。0 不应用这些补丁。 | Series S 上未用 DLSS 时开启更快（一次测量中约 31 对比 28.5 fps）。 |
| `VICTORY_TITLE_PRIORITIES` | 0 = 按游戏设置 | 提升（未设置） | *高级。* 游戏空闲和最低优先级线程（包括其流式线程）提升到低于正常，使其他程序和我们自己的工作线程不会挤占加载。0 保持游戏自身的优先级。 | 0 可能使加载延迟（一次测试中平均 1.1 s）。 |
| `VICTORY_TITLE_SLOW_SPREAD` | 1 = on | off（未设置） | *高级。* 在带快慢核的 CPU 上：落到慢核上的游戏工作线程组可在任意慢核上运行，而非固定在少数几个。 | 一次 Core Ultra 7 265KF 测试中更快（帧时间约低 5%）。 |
| `VICTORY_TITLE_WATCHDOG` | 1 = 不改动游戏看门狗 | off：看门狗被静默 | *高级。* 游戏帧停止 30 秒时会自行终止，表现为崩溃；victory.exe 会让该看门狗退出，使慢速 PC 上的长时间停顿（着色器构建、流式载入）不被当作崩溃。1 保持游戏看门狗原样。 | 无。 |

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_SKIP_TO_IIS` | 1，或 all | off（未设置） | 开启游戏自身的 -skipToIIS 启动开关：标记的场景（开场场景）以 100 倍速播放，转瞬即过；all 则加快每个场景。供测试使用。 |
| `VICTORY_WARMUP_MARK` | 文件路径 | 未设置 | 内部项：预热重启完成后写入的标记文件。目前 victory.exe 中没有任何内容设置它；不设置时重启不带标记。 |

</details>

<details><summary><b>Files, folders and saves</b>（文件、文件夹与存档，28 项设置）</summary>

| 设置项 | 可选值 | 默认值 | 作用 | 性能 |
| --- | --- | --- | --- | --- |
| `VICTORY_CACHE_DIR` | 文件夹路径 | %LOCALAPPDATA%\victory\cache（或 VICTORY_HOME 下的 cache 文件夹） | 转换后的着色器、管线和打过补丁的游戏镜像存放位置。C: 盘已满时可移到其他盘（VICTORY_HOME 可一次性移动全部）。在此指定文件夹后，旧版本着色器不会被删除，且仅当其管线缺失时才运行首次启动预载。 | 无。 |
| `VICTORY_DATA_DIR` | 文件夹路径 | %LOCALAPPDATA%\victory\data（或 VICTORY_HOME\data） | 游戏存档存放位置。设置它可把存档放在其他盘。作为 Windows 环境变量设置。 | 无。 |
| `VICTORY_FIDELITYFX_DIR` | 文件夹路径 | 自动查找：%LOCALAPPDATA%\victory\amd-fidelityfx（victory get-fsr 放置处），或 victory.exe 旁的 fidelityfx 文件夹 | 存放 FSR 3（及实验性 FSR 4）帧生成所用 AMD FidelityFX 文件的文件夹。仅当你把这些文件放在别处时才需要；缺少它们时，victory.exe 会提示一次下载（约 30 MB）。 | 无。 |
| `VICTORY_GAME_DIR` | 文件夹路径 | 未设置 | 你自己游戏副本所在的文件夹，供 Play-VIctory.cmd 和开发者工具使用（否则它们从 victory.toml 读取）。 | 无。 |
| `VICTORY_HOME` | 文件夹路径 | %LOCALAPPDATA%\victory | 本程序所有内容的存放文件夹：设置、日志、着色器缓存、存档和下载。C: 盘已满时很有用（例如 setx VICTORY_HOME D:\victory）。作为 Windows 环境变量设置，不要写在设置文件中——设置文件本身就位于此文件夹。 | 无。 |
| `VICTORY_SHADER_CACHE_DAYS` | 天数 | off（未设置：不删除） | 从着色器缓存中删除这么多天未使用的转换后着色器。跨多个版本保留的缓存曾达到 2.7 GB。 | 节省磁盘空间；被删除的着色器需要时会重新构建。 |
| `VICTORY_STREAMLINE_DIR` | 文件夹路径 | 自动查找：%LOCALAPPDATA%\victory\nvidia-sdk\Streamline\bin\x64，或 victory.exe 旁 | 存放 NVIDIA Streamline、DLSS 和帧生成文件的文件夹。仅当你把它们放在别处时才需要。 | 无。 |
| `VICTORY_ARCHIVE_CHECK` | 0 = 跳过检查 | on（已检查） | *高级。* 已知游戏版本启动前，检查其 .rpf 归档：每个归档必须位于可执行文件旁，且开头为有效归档。缺失或损坏（例如下载中断后续传导致）会停止启动并提示其名称；0 跳过此检查。 | 无。 |
| `VICTORY_CONFIG` | 文件路径 | victory.toml | *高级。* 由哪个配置文件（victory.toml）指定游戏、缓存和存档文件夹，供开发者工具以及未另行设置的运行使用。 | 无。 |
| `VICTORY_DSTORAGE_BUFFERS` | 0 = off | on（未设置） | *高级。* 每个加载工作线程保留几个读取缓冲供下次读取使用，而非每次都申请新内存。两种方式加载的数据相同。 | 开启加载更快（Windows 内存操作更少）。 |
| `VICTORY_DSTORAGE_HALF` | 1 = on | off（未设置） | *高级。* 加载队列在填充一半时自行发出，如同 PC DirectStorage 的做法。默认关闭，因为游戏只有在全部加入队列后才填充加载列表，过早发出会把已加载数据送到错误位置。 | 未测量；开启可能破坏加载。 |
| `VICTORY_DSTORAGE_IO` | one, handles, overlapped, direct, windows | handles | *高级。* 加载时如何读取游戏文件：one = 所有工作线程共用一个文件句柄；handles = 每个工作线程一个；overlapped = 单句柄并行读取；direct = 每个工作线程一个，跳过 Windows 文件缓存；windows = 实验性 PC DirectStorage。 | 未测量。 |
| `VICTORY_DSTORAGE_POLL_WAIT_US` | 微秒数（0 到 2000） | 0 (off) | *高级。* 游戏检查一项尚未完成的加载时，最多等待这么久，使刚好随后完成的加载能立即被发现，而非晚一毫秒。 | 未测量。 |
| `VICTORY_DSTORAGE_PRIORITY` | -2 到 2 | -1（低于正常） | *高级。* 加载工作线程的优先级。低于正常可让场景流式载入时每帧等待的线程先运行（一段密集过场动画中，正常优先级下它们每帧等待 9.5 ms）。 | -1 有助于流式载入期间的帧时间；取值更高可能拖慢帧。 |
| `VICTORY_DSTORAGE_RETRIES` | 数字 | 12（约 1.5 s） | *高级。* 写入游戏内存的加载被 Windows 暂时拒绝时，请求失败前重试的次数。 | 未测量。 |
| `VICTORY_DSTORAGE_STAGING_MB` | MB 数 | 256 MB | *高级。* 进行中加载的最小预留空间，无论游戏请求多小（它请求 32 MB），使大块数据不会拖慢其他加载工作线程。 | 取值越高内存占用越多。 |
| `VICTORY_DSTORAGE_STAGING_NEXT` | 1 = on | off（未设置） | *高级。* 大型加载放不进预留空间时，让较小的加载先行开始，而非拖住所有工作线程；某加载的文件数据读完后立即释放其空间。 | 未测量。 |
| `VICTORY_DSTORAGE_WORKERS` | 数字 | 帧线程未占用的处理器数 | *高级。* 加载时解包游戏数据的线程数。默认数量等于每帧等待线程未占用的处理器数。 | 线程越多加载可能越快，但会与游戏争抢 CPU。 |
| `VICTORY_FILE_BUFFERED` | 0 = off | on（未设置） | *高级。* 打开读取的游戏文件经过 Windows 文件缓存和预读，而非游戏请求的无缓冲读取（加载时约 80,000 次小读取）。数据相同。 | 开启加载更快。 |
| `VICTORY_READ_BOUNCE` | 1 = on | off（未设置） | *高级。* 大型文件读取（64 KB 及以上）先经过我们的一块缓冲，再复制进游戏内存。这是针对一台 PC（Ryzen、Windows 10）的修复：该机器上大型读取会留下成片零数据，游戏在启动约 2 s 后停止。 | 加载略慢；未测量。 |
| `VICTORY_SKIP_FILE_CHECK` | 1 = 跳过 | off（已检查） | *高级。* 已知版本启动前，检查所需游戏文件；缺失文件会停止启动并提示其名称（否则游戏会在稍后停止且不说明原因）。1 跳过此检查。 | 无。 |

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_MENU_ARGS` | 启动器选项 | 每次启动由 victory.exe 设置 | 内部项：F1 菜单重新启动游戏时使用的选项（SAVE AND RESTART NOW、预载、清除缓存）。不应手动设置。 |
| `VICTORY_MENU_CWD` | 文件夹路径 | 每次启动由 victory.exe 设置 | 内部项：启动器启动时所在的文件夹，使从 F1 菜单重启时从同一位置启动。不应手动设置。 |
| `VICTORY_MENU_EXE` | 文件路径 | 每次启动由 victory.exe 设置 | 内部项：F1 菜单重启时再次启动的游戏可执行文件。不应手动设置。 |
| `VICTORY_MENU_FILE` | 文件路径 | victory.exe 将其设为设置文件路径 | F1 菜单保存设置的位置。victory.exe 每次启动时设置；玩家无需设置。 |
| `VICTORY_MENU_PLAY` | 文件路径 | 每次启动由 victory.exe 设置 | 内部项：F1 菜单重启游戏时运行的启动器。缺少它时，菜单会重启自身程序，或要求你自行重新启动启动器。不应手动设置。 |
| `VICTORY_SAVE_DATA` | 文件夹路径（由程序设置） | 由程序设置 | 非设置项：程序启动时将其设为当前运行游戏的存档文件夹，供存档导出和导入工具使用。 |
| `VICTORY_SAVE_SHARE` | 文件夹路径（由程序设置） | 由程序设置 | 非设置项：程序启动时将其设为游戏旁的 Saves 文件夹，EXPORT SAVE 和 IMPORT SAVE 在该处工作。 |

</details>

<details><summary><b>Logs and diagnostics</b>（日志与诊断，104 项设置）</summary>

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_ASYNC_LOG` | 1 = on | off（未设置） | 游戏发起、完成并交还某个后台（异步）系统调用时各写一行日志，并列出滞留过久仍未完成的调用。用于排查挂起。 |
| `VICTORY_ASYNC_LOG_MS` | 毫秒数 | 5000 ms | 配合 VICTORY_ASYNC_LOG=1：后台调用滞留多久后，日志才将其列出。 |
| `VICTORY_BARRIER_STATS` | 1 = on | off（未设置） | 按类型记录程序的 GPU 屏障，以及游戏对先前着色器写入的等待中有多少可证明是不必要的。 |
| `VICTORY_BENCH_CSV` | 文件路径 | 未设置 | 将每帧的帧号、启动以来时间、帧时间和绘制次数写入该路径下一个新建的 CSV 文件，供基准测试用。该文件必须尚不存在。 |
| `VICTORY_BOOK` | 0 = off | 开启 VICTORY_D3D12_DRED 或 VICTORY_SLOT_CHECK 时开启 | 记录每一次显卡内存分配，使设备丢失（驱动重置）报告能指出出错地址上是什么。0 不做任何记录。解析仅适用于 AMD 显卡；其他显卡上无法指出名称。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_BVH_TRACE` | 1 = on | off（未设置） | 记录尺寸始终未到达或已过时的光线追踪结构拷贝，以及覆盖在其他结构之上的拷贝。 |
| `VICTORY_CALL_STATS` | 1 = on | off（未设置） | 按类型统计游戏的绘制调用及其耗时，写入日志。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_CAPTURE` | 文件夹路径 | off（未设置） | 将显示的帧保存为该文件夹下的 PNG 文件（第 1、2、4、8 帧，依此类推，尺寸为一半），用于检查最终到达屏幕的内容。仅诊断版构建可用；普通构建不会保存任何画面。 |
| `VICTORY_CAPTURE_AHEAD` | 1 = on | off（未设置） | 配合画面捕获（VICTORY_CAPTURE）：帧完成后由一个线程写入保存的帧，而不是每次保存帧时都让呈现等待显卡。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_CAPTURE_FRAMES` | 帧号，逗号分隔 | 未设置 | 将 VICTORY_CAPTURE 设为文件夹时，这些帧被保存为图片，并记录其绘制。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_CAPTURE_ON_REQUEST` | 1 = on | off（未设置） | 配合 VICTORY_CAPTURE：捕获文件夹中一出现名为 next-frame.request 的文件，就保存下一帧（每秒查找四次）。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_CAPTURE_WORLD` | 任意值 = on | off（未设置） | 配合 VICTORY_CAPTURE：保存从世界第一帧（首批达到 500 次或以上绘制的那一帧）起算的第 2、6、30、80 帧。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_CAPTURE_WORLD_ALSO` | 帧号，逗号分隔 | 未设置 | 配合 VICTORY_CAPTURE_WORLD：额外保存的帧，从世界第一帧起算。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_CAPTURE_WORLD_SECONDS` | from,to[,every] | 未设置 | 配合 VICTORY_CAPTURE_WORLD：还保存世界第一帧之后从 from 秒到 to 秒之间每隔 every 帧（未给出时为 1）的每一帧，使每次运行都能在同一时刻截到同一段过场动画画面。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_CARD_ACCOUNTING` | 1 = on | off（未设置） | 显卡显存首次不够装下纹理时，以及此后每 5 秒，记录哪些等待中的纹理槽位在显卡上放了什么。 |
| `VICTORY_CARD_BREAKDOWN` | 任意值 = on | off（未设置） | 在每秒一次的内存日志行中，按类型补充显存占用明细。 |
| `VICTORY_CARD_METER` | 0 = off | on（未设置） | 为显卡上每一组工作计时（每组两个时间戳），并按工作类型把显卡耗时计入帧率日志行。所有构建中均开启。 |
| `VICTORY_CARD_METER_PIPELINES` | 1 = on | off（未设置） | 还在游戏的列表内部按逐个着色器为显卡工作计时。 |
| `VICTORY_CARD_SPANS` | 1 = on | off（未设置） | 用显卡自身时间戳测量每次提交在显卡上工作多久，写入日志。 |
| `VICTORY_CENSUS_INLINE` | 1 = on | off（未设置） | 日志所需的纹理普查按旧做法在持有纹理锁的情况下一次性完成，而不是在独立线程上分小块进行。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_CENSUS_S` | 秒数；0 = 从不 | 60 秒 | 每隔多久进行一次日志所需的纹理普查。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_CPU_LOG` | 1 = on | off（未设置） | 每秒按 CPU 核心记录各线程在拷贝游戏内存和堆遍历上花的时间，以及在快速核心上占用的比例。 |
| `VICTORY_CRASH_SAVE` | &lt;rva>:&lt;length>,...，十六进制 | off（未设置） | 崩溃时，将游戏内存的这些范围写入缓存文件夹中的 crash-&lt;rva>.bin 文件，供调试用。仅诊断版构建可用。 |
| `VICTORY_D3D12_DEBUG` | 1 = on | off（未设置） | 开启 Direct3D 12 调试层，其消息随后出现在日志和 GPU 错误报告中。需要安装 Windows 图形工具。 |
| `VICTORY_D3D12_DRED` | 1、light、faults | off（未设置） | 为设备丢失（驱动重置）记录数据：1 记录全部（慢），light 记录停在哪一个列表和命令，faults 仅记录出错地址（开销小到可边玩边开）。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_D3D12_GBV` | 1 = on | off（未设置） | 开启 D3D12 调试层（VICTORY_D3D12_DEBUG）时，开启基于 GPU 的验证：错误的描述符索引变为指出对应命令的消息，而不是 GPU 故障。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_DESC_WHY` | 1 = on | off（未设置） | 输出着色器转换器为何这样处理一次资源读取。供转换器开发者使用。 |
| `VICTORY_DSTORAGE_LOG` | 文件路径 | off（未设置） | 将每次加载请求、状态更新、打开的文件和内存映射开销连同时间记录写入该文件，用于研究加载与流式载入。 |
| `VICTORY_DSTORAGE_STUCK_MS` | 毫秒数，0 = off | 0 (off) | 每秒记录超过该时长仍未完成的加载命令，以及它卡在哪个阶段。用于排查挂起的加载。 |
| `VICTORY_DSTORAGE_TRACE` | 0、1、2 | 0 (off) | 加载追踪：1 记录每个批次，以及内存发生不该有的变更的每个请求；2 记录每个请求。 |
| `VICTORY_DUMP_RAW` | 1 = on | off（未设置） | 开启目标转储时，还写入宽度不超过 1500 像素的目标原始字节。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_DUMP_READS` | 1 = on | off（未设置） | 开启目标转储时，还保存显卡在更早帧写入、被着色器读取的纹理。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_DUMP_TARGETS` | 1 = on | off（未设置） | 配合 VICTORY_CAPTURE 与 VICTORY_CAPTURE_FRAMES：把这些帧绘制到的每张纹理保存为 PNG。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_DUP_CENSUS` | 秒数 | off（未设置） | 启动后经过该秒数时执行一次，记录有多少游戏内存存在多于一份拷贝。该过程在一个线程上读取约 4 GB 内存。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_FACE_WATCH` | 1 = on | off（未设置） | 每帧记录一行面部程序写入的缓冲区信息，用于排查过场动画中嘴巴和眉毛不动的问题。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_FAULT_BOOK` | 文件路径 | 未设置 | 在设定时刻把游戏对受监视内存的写入故障记录 40 帧，写入以该路径命名的文件。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_FAULT_BOOK_AT` | 启动后秒数，逗号分隔 | 150,210,270 | 配合 VICTORY_FAULT_BOOK：在何时记录。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_FETCH_CHECK` | 1 = on | off（未设置） | 检查从显卡取回的数据块是否存在写入了一半的情况，并在帧率日志行中计数。 |
| `VICTORY_FILL_WAIT_CHECK` | 1 = on | off（未设置） | 记录常量填充前的等待是否改变了被填充的字节，用于找出不必要的等待。 |
| `VICTORY_FOLD_DUMP` | 文件夹路径 | off（未设置） | 配合 VICTORY_WAVE_WHY：把改写后的着色器代码以文本形式保存到该文件夹。供转换器开发者使用。 |
| `VICTORY_FRAME_SAMPLES` | 1 = on | off（未设置） | 每帧随帧率日志行记录两次呈现之间的时间。 |
| `VICTORY_FSR_FRAMEGEN_DEBUG` | 1 = on | off（未设置） | 在画面上叠加绘制 FSR 3 帧生成的撕裂线与节奏线。 |
| `VICTORY_GAMEPAD_LOG` | 1 = on | off（未设置） | 每个手柄槽位记录一次手柄的读取方式，以区分是手柄不工作，还是完全未被识别。 |
| `VICTORY_GPU_RO_CHECK` | 1 = on | off（未设置） | 检查是否有着色器写入被假定为只读的内存范围，若有则发出警告。同时关闭 VICTORY_GPU_RO_SKIP。 |
| `VICTORY_GPU_TIMES` | 1 = on | off（未设置） | 为每条记录在案的 GPU 命令计时，按着色器汇总，每五秒出一份报告；不改变工作的发送方式。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_GPU_TIMING` | 1 = on | off（未设置） | 一次提交中的每个列表各自独立运行并计时，缓慢的列表逐条命令记录。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_HW_RT_WHY` | 1、2 | off（未设置） | 记录着色器中的光线追踪循环为何能或不能移到显卡 RT 核心上；2 输出更多信息。 |
| `VICTORY_IMAGE_HOLD` | name=offset:bytes=value, ... | off（未设置） | 每秒十次把游戏内存中的指定数值固定住（例如世界时钟），使相互对比的测试运行呈现同一画面。仅供测试。 |
| `VICTORY_IMAGE_WATCH` | name=offset:bytes, ... | off（未设置） | 每秒记录一次从游戏内存中选取的数值（例如游戏自身的流式载入计数器），用于对比两次运行。 |
| `VICTORY_INPLACE_PROBE` | 0、1、2 | 0 (off) | 测试本机显卡驱动对原地复用内存允许到什么程度，并把哪些游戏内存可以这样使用的普查写入日志（运行后 30 秒和 150 秒各一次）。2 还会短暂打开游戏自身内存的一部分。 |
| `VICTORY_INPLACE_PROBE_MB` | MB 数（至多 1024） | 64 MB | VICTORY_INPLACE_PROBE 测试使用的内存大小。 |
| `VICTORY_LAND_READS` | 0、1（1 = on） | off（未设置） | 统计在显卡再次写入之前，CPU 是否读取了着色器写回游戏内存的内容，并记录哪些范围从未被读取（作为 VICTORY_LAND_LEAVE 的输入）。 |
| `VICTORY_LIST_PUT_CHECK` | 0、1、2 | 0 (off) | 1 首次记录绘制列表的写入位置或上限在应为非零处不为零的情况，连同调用它的游戏代码；2 还会把它们重置为零。 |
| `VICTORY_LIST_SLOTS` | 着色器哈希前缀的逗号列表 | none（未设置） | 用于逐帧列表：在列出的某个像素着色器完成一次绘制后，列出它可选取哪些纹理，以及游戏和程序在这些纹理上各持有什么。用于排查纹理缺陷。 |
| `VICTORY_LOG` | error、warn、info、debug、trace，或一个过滤器 | info | 写入日志的详细程度。debug 和 trace 记录多得多，但仅诊断版构建可用；普通发行版记录 info 及以上级别。 |
| `VICTORY_LOG_FILE` | 文件路径 | 每次启动时在 %LOCALAPPDATA%\victory\logs 下新建一个文件（`victory.exe` 保留最新的 10 个） | 每条日志行同时写入的文件。`victory.exe` 每次启动自行命名新文件，因此在它那里设置此项无效；此项供以其他方式启动游戏时使用。 |
| `VICTORY_LOG_SYNC` | 1 = on | off（未设置） | 日志行按旧做法由记录它的线程立即写入，而不是交给独立的写入线程（写入线程跟不上时会丢行）。 |
| `VICTORY_LOOSE_PSO_TRACE` | 0、1（1 = on） | off（未设置） | 记录游戏从自身缓存部件加载着色器的请求，并与它们所属的程序对应起来。 |
| `VICTORY_LOOSE_PSO_TRACE_LIMIT` | 记录条数（1 到 32768） | 1024 | 配合 VICTORY_LOOSE_PSO_TRACE：每类请求记录多少条。 |
| `VICTORY_MEMORY_DUMP` | 文件夹路径 | off（未设置） | 该文件夹中一出现名为 go 的文件，就把显卡持有的光线追踪内存写出到该文件夹，供离线研究。 |
| `VICTORY_MEMORY_MAP` | 0、1（0 = off） | 1 (on，仅诊断版构建) | 诊断版构建中遍历整个地址空间，在日志中输出内存映射行。0 不做遍历。 |
| `VICTORY_MEMORY_REPORT` | 0、1 | 未设置（仅当有副本不得不留在系统内存时才记录该行） | 每 5 秒输出一行日志，说明程序缓冲区放置在何处，哪些副本留在系统内存以及原因。1 始终记录；0 从不记录。 |
| `VICTORY_MEMORY_TRACE` | 0、1（1 = on） | off（未设置） | 每 5 秒随内存放置报告记录游戏进程的内存占用。 |
| `VICTORY_MEM_PROBE` | 秒数 | off（未设置） | 每隔这么多秒，对比普通内存测量 CPU 读写显卡同样可见内存的速度，并记录日志。用于排查部分运行在几分钟后出现的变慢。 |
| `VICTORY_MENU_NO_DLSS_NOTE` | 无 | 并非设置项 | 内部项：因 DLSS 关闭而关掉某功能（帧生成，或需要 DLSS 的 Series S 尺寸）时，`victory.exe` 显示的消息。从不作为设置保存或读取。 |
| `VICTORY_PAD_LOG` | 1 = on | off（未设置） | 记录 Stadia 手柄每次按键变化及其原始编码，用于核对按键布局。 |
| `VICTORY_PIPELINE_DROP_LOG` | 0、1（0 = off） | 1 (on) | 记录一帧中被跳过的绘制当时在等待哪些着色器（每秒至多 4 行）。 |
| `VICTORY_POKE` | &lt;rva>:&lt;byte>,...，十六进制 | off（未设置） | 调试辅助：每秒两次把这些字节写入游戏内存。仅诊断版构建可用。 |
| `VICTORY_POOL_STATS` | 0、1（1 = on） | off（未设置） | 每五秒记录纹理内存块的填充程度，以及纹理在各块之间的分布。 |
| `VICTORY_POP_ALL` | 0、1（1 = on） | off（未设置） | 配合 VICTORY_POP_WATCH 与 VICTORY_POP_FOLDER：保存被监视的每一帧的小图，而不只是纹理跳变前后的帧。 |
| `VICTORY_POP_FOLDER` | 文件夹路径 | off（未设置） | 配合 VICTORY_POP_WATCH：把每次纹理跳变帧前后的三张图片（至多 200 次，宽 640 像素）保存到该文件夹。 |
| `VICTORY_POP_WATCH` | 秒数时间范围，例如 60-90,200-230 | off（未设置） | 启动后的这些时段内，每个显示帧都被回读并与相邻帧对比，统计并记录跳变的纹理：某一帧发黑、发灰或错误，或突然变化。 |
| `VICTORY_PRESENT_TRACE` | 文件路径 | off（未设置） | 将每个显示帧连同精确计时逐行写入该文件，用于研究帧节奏。 |
| `VICTORY_PROCESS_HEAPS` | 0、1（1 = on） | off（未设置） | 把进程的 Windows 堆（已使用、已提交、空闲但保留）补充到日志的内存行中。 |
| `VICTORY_PROCESS_MEMORY` | 0、1（0 = off） | 1 (on) | 每五秒记录游戏进程内存由什么占用（游戏、程序、驱动、文件）。0 不输出该行。 |
| `VICTORY_PROFILE` | from,to,ms,file（多组以 ; 分隔） | off（未设置） | 采样两个时刻（秒）之间最忙线程的时间去向，并把计数写入文件。用于排查拖慢帧的原因。 |
| `VICTORY_QUEUE_CENSUS` | 0、1（1 = on） | off（未设置） | 在日志中统计游戏发往各 GPU 队列（计算、拷贝）的工作量；这些队列在此处都运行在同一个队列上。 |
| `VICTORY_QUEUE_GAPS` | 0、1（1 = on） | off（未设置） | 记录帧与帧之间 GPU 队列为何空闲（没有发送工作、仍在记录、等待围栏或某个数值）。 |
| `VICTORY_REFRESH_CHECK` | 0、1（1 = on） | off（未设置） | 每次刷新一份副本后，采样游戏内存，记录未获通知就发生变化的块（即显卡可能读到旧字节的位置）。 |
| `VICTORY_RELAY_TIMING` | 1 = on | off（未设置） | 当中继线程等待显卡或等待其锁耗时较长时，写出等待时长的日志行。用于排查一帧的时间花在哪里。 |
| `VICTORY_REMAP_TIMING` | 1 = on | off（未设置） | 记录游戏中缓慢的页面映射操作：等待锁多久，映射本身耗时多久。 |
| `VICTORY_SHADER_CAPS` | 1 = on | off（未设置） | 对于驱动拒绝、但显卡支持其全部要求的管线，再直接向驱动重试一次并记录结果。用于我们手头没有的显卡的缺陷报告。 |
| `VICTORY_SHADER_LOOP_LIMIT` | 一个数字 | 1048576 | 转换后的着色器循环在被退出前最多可运行多少次（仅诊断版构建）。把限额定得低很多可看出失控循环是否拖慢帧。更改后着色器会重新构建，在重建完成前预计会有卡顿。 |
| `VICTORY_SHADER_SAVE` | 文件夹路径 | off（未设置） | 把游戏使用的每个着色器按游戏原始形态和转换后形态保存到该文件夹，目录名采用崩溃报告中标识它的哈希。开发者着色器工具也使用此项。 |
| `VICTORY_SLOT_CHECK` | 1 = on | off（未设置） | 崩溃发生前，由一个线程遍历描述符堆，记录指向已释放内存的槽位。仅可解析 AMD 描述符。 |
| `VICTORY_STACKS` | 秒数，逗号分隔 | off（未设置） | 在启动后的给定时刻输出每个线程所处位置，用于排查游戏在等待什么。 |
| `VICTORY_STACKS_AT_KILL` | 1 = on | off（未设置） | 游戏自行结束时（其看门狗在帧停止 30 秒后触发），输出其他每个线程卡在何处。 |
| `VICTORY_STREAMLINE_LOG` | 文件夹路径（0 = off） | off（未设置） | 把 NVIDIA Streamline 自身的详细日志（DLSS 与帧生成）写入该文件夹。 |
| `VICTORY_SUBMISSION_TIMING` | 1 = on | off（未设置） | 记录一次缓慢提交（10 ms 或以上）各阶段耗时。 |
| `VICTORY_THIN_REPEAT` | 1 = on | off（未设置） | 仅诊断版构建：统计每个转换后的列表有多少内容与前一到三帧逐字重复，以看出复用列表能节省多少。仅做计数。 |
| `VICTORY_TIMELINE` | 文件路径，或 seconds,frames,file | off（未设置） | 记录若干帧的时间线（所有线程的工作与等待），输出为 Chrome 追踪文件加一份文本摘要；默认从运行 60 秒后开始。 |
| `VICTORY_TIMELINE_AT` | 秒数 | 60 | 配合 VICTORY_TIMELINE：运行开始多少秒后启动记录。 |
| `VICTORY_TIMELINE_FRAMES` | 帧数（1 到 60） | 3 | 配合 VICTORY_TIMELINE：记录多少帧。 |
| `VICTORY_TIMELINE_STALL` | 秒数（0 = 从不） | 10 | 配合 VICTORY_TIMELINE：记录期间若这么长时间没有新帧到来，就把目前已记录的内容写出（用于挂起排查）。 |
| `VICTORY_TIMER_LOG` | 1 = on | off（未设置） | 每秒记录一次游戏自身的计时器（帧时间、限速器、游戏时间步进），用于检查任意帧率下游戏时间是否与真实时间一致。所有构建中均可用。 |
| `VICTORY_TRAIL` | 0 = off | on（未设置） | 保留程序近期在显卡上操作的简短列表；若图形设备丢失（崩溃），将其写入日志。0 不保留任何内容。 |
| `VICTORY_UNIFIED_STATS` | 1 = on | off（未设置） | 按内存类型统计着色器写入的字节数，供日志使用。 |
| `VICTORY_UPCOPY_CHECK` | 1 = on | off（未设置） | 在显卡上检查上传的数据是否比显卡所持有的更旧，记录出现该情况的缓冲区。 |
| `VICTORY_VOICE_LOG` | 毫秒数 | off（未设置） | 每隔这么多毫秒，为每个正在播放的声音流写一行日志（仅诊断版构建）。用于排查音频问题。 |
| `VICTORY_WALLS_TRACE` | 1、2 | off（未设置） | 记录判定摄像机是否在房间内时提供给游戏的内容（用于排查墙体缺失缺陷）；1 还记录失败的文件读取，2 记录每次文件读取。 |
| `VICTORY_WATCH` | &lt;rva>,...，十六进制 | off（未设置） | 调试辅助：游戏内存中的指定数值每次变化时记录（每 5 ms 检查一次）。仅诊断版构建可用。 |
| `VICTORY_WAVE_WHY` | 1 = on | off（未设置） | 输出某个着色器为何保留主机 64 宽线程组，以及它采用了哪种转换。供转换器开发者使用。 |
| `VICTORY_XMA_DUMP` | 文件夹路径 | off（未设置） | 把前 32 个声音流的数据保存到该文件夹，用于在游戏之外测试音频解码器（仅诊断版构建）。 |
| `VICTORY_XMEM_SECTIONS` | 1 = on | off（未设置） | 记录游戏共享内存块的创建与释放时机。 |

</details>

<details><summary><b>Tests and developer tools</b>（测试与开发者工具，143 项设置）</summary>

用于日志与测试：

| 设置项 | 可选值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `VICTORY_A` | 无 | 并非设置项 | 并非设置项：仅在程序自身测试内部使用的名称。 |
| `VICTORY_AB` | seconds,NAME[,NAME...]（至多 8 个开关名） | off（未设置） | 用于测量：游戏运行中每隔这么多秒，列出的开关切换到下一个 on/off 组合，各阶段的帧时间写入日志，使一次运行即可在同一场景中对比两侧。仅诊断版或 A/B 测试构建可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_ACCEPTANCE` | 1 = on | off（未设置） | 仅供缓冲区池的开发者测试：设为 1 时，若池化缓冲区的创建速度达不到单个缓冲区的五倍，测试即失败。 |
| `VICTORY_AUDIO_CAPTURE_OF` | 进程编号（内部设置） | 未设置 | 并非设置项：当 VICTORY_AUDIO_CAPTURE 指定了 .wav 文件时，程序自行为录制游戏声音的辅助进程设置此项。 |
| `VICTORY_B` | 无 | 并非设置项 | 并非设置项：仅在程序自身测试内部使用的名称。 |
| `VICTORY_BARRIER_TEST` | groups、indirect、both、cycle | off（未设置） | 计时实验：略去游戏在各段 GPU 工作之间的部分等待（groups、indirect 或 both），或在这些模式间轮流切换。缺少等待时着色器可能读到未完成的数据，画面可能损坏。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_BARRIER_TEST_SECS` | 秒数 | 90 秒 | 配合 VICTORY_BARRIER_TEST=cycle：每种模式运行多久。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_BCPACK_CASES` | 文件夹路径 | 未设置 | 纹理解包器开发者测试所用的参考纹理数据。 |
| `VICTORY_BCPACK_TABLES` | 文件路径 | 未设置 | 纹理解包器开发者测试所用的格式表。 |
| `VICTORY_BENCH_CAPTURE` | 1 = on | off（未设置） | 仅供测量保存 GPU 结果对显卡开销的开发者测试；游戏不读取此项。 |
| `VICTORY_BENCH_CHUNKS` | 文件夹路径 | 未设置 | 游戏数据解包器开发者基准测试所用的已保存数据块文件夹。游戏不使用此项。 |
| `VICTORY_BENCH_CS` | 文件路径 | 未设置 | 仅供开发者测量测试：对该文件中的另一份着色器源码计时；游戏不读取此项。 |
| `VICTORY_BENCH_FILE` | 文件路径 | 未设置 | 仅供开发者测量测试：用于绕过 Windows 缓存读取的大文件；游戏不读取此项。 |
| `VICTORY_BENCH_HOLES` | 0 = 无空洞 | on（未设置） | 仅供内存刷新的开发者测量测试；游戏不读取此项。 |
| `VICTORY_BENCH_LOAD` | 线程数 | 0 | 仅供开发者测量测试：在其旁边运行这么多繁忙线程；游戏不读取此项。 |
| `VICTORY_BENCH_N` | 运行次数 | 3 | 仅供显卡的开发者测量测试：每种方式运行多少次；游戏不读取此项。 |
| `VICTORY_BENCH_S` | 秒数 | 5 或 30，视测试而定 | 仅供显卡的开发者测量测试：每种运行多久；游戏不读取此项。 |
| `VICTORY_BENCH_THREADS` | 线程数 | 4 | 仅供显卡的开发者测量测试：多少个线程创建内存块；游戏不读取此项。 |
| `VICTORY_BENCH_WARP` | 任意值 = on | off（未设置） | 仅供开发者测量测试：在 Windows 软件渲染器而非显卡上运行；游戏不读取此项。 |
| `VICTORY_BLOCK_WAY` | 测试模式名称 | 未设置 | 仅供每个进程只运行一种方式的显卡开发者测量测试；游戏不读取此项。 |
| `VICTORY_BUILD` | 无 | 程序构建时确定 | 并非设置项：编译进程序的构建名称（显示在统计面板中，并用于判断某个构建是否首次启动）。 |
| `VICTORY_BUILD_NAME` | 一个名称 | git 标签 | 仅编译程序时使用：用于替代按 git 标签生成的构建名称。游戏不读取此项。 |
| `VICTORY_BVH_QUARANTINE` | 1 = on | off（未设置） | 光线追踪构建器的一项检查：其写入内容只留在程序的副本中，绝不进入游戏内存。不能用于游玩：此后游戏得不到它的任何结果。 |
| `VICTORY_C` | 无 | 并非设置项 | 并非设置项：仅在程序自身测试内部使用的名称。 |
| `VICTORY_CACHE_BVH_NO_HIT_KEY_CHILD` | 无 | 并非设置项 | 并非设置项：由着色器缓存键的开发者测试内部设置。 |
| `VICTORY_CACHE_KEY_CHILD` | 无 | 并非设置项 | 并非设置项：由着色器缓存键的开发者测试内部设置。 |
| `VICTORY_CHECK_DEGRADE` | 1 = on | off（未设置） | 仅供放大器与帧生成自检：当要求的帧数过高时，在关闭放大和帧生成的状态下继续运行。 |
| `VICTORY_CHECK_FG_CAP_2` | 1 = on | off（未设置） | 仅供帧生成自检：假装显卡最多支持 2x。 |
| `VICTORY_CHECK_MOTION` | 1 = on | off（未设置） | 仅供放大器自检：测试画面发生移动。 |
| `VICTORY_CHECK_SKIP_EVALUATE` | 1 = on | off（未设置） | 仅供放大器自检：略去放大调用本身。 |
| `VICTORY_CHECK_SPLIT_TOKEN` | 1 = on | off（未设置） | 仅供放大器自检：放大与帧生成像较早的构建那样使用各自独立的帧编号。 |
| `VICTORY_CHECK_SR_ASYNC` | 1 = on | off（未设置） | 仅供放大器自检：放大工作发送后不等待其完成。 |
| `VICTORY_CHECK_SR_INIT_FAIL` | 1 = on | off（未设置） | 仅供帧生成自检：故意让放大启动失败。 |
| `VICTORY_CHECK_TEARDOWN` | 0 = 略去 | on（未设置） | 仅供放大器自检：0 略去结束时关闭 Streamline 的步骤。 |
| `VICTORY_CONSOLE_DXC` | 文件路径 | 未设置 | 开发者对比测试所用着色器编译器的路径。游戏不使用此项。 |
| `VICTORY_COPY_MODE` | plain、none | guarded（未设置） | 程序对游戏内存的副本以何种方式运行：guarded（正常）、plain，或完全不做。仅供计时；none 会损坏画面。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_D3D12_WARP` | 1 = on | off（未设置） | 在 Windows 软件渲染器而非显卡上运行游戏，使着色器的非法内存访问变成崩溃报告，而不是 GPU 故障。仅诊断版构建中可用，发行版 `victory.exe` 中不含。 |
| `VICTORY_DESERIALIZE_DUMP` | 文件夹路径 | 未设置 | 把游戏加载的主机着色器描述写入该文件夹中的文件，供开发使用。 |
| `VICTORY_DIFF_ONLY` | 测试用例名称 | 未设置 | 只运行开发者着色器对比测试中指定的用例。 |
| `VICTORY_DISPLAY_PROFILE_TEST_IMAGE` | 文件路径（正式版游戏可执行文件） | off（未设置） | 仅供程序自身测试：指定 1440p 与内存补丁测试所对照的正式版游戏可执行文件。不是游戏设置。 |
| `VICTORY_DS_EXPECT_LIMITS` | 1 | 未设置 | 仅供加载代码的开发者测试使用。 |
| `VICTORY_DUMP_MATCH` | &lt;folder>;&lt;text>\|&lt;text>... | off（未设置） | `victory translate` 的开发者工具：把名称或哈希匹配其中任一文本的着色器容器按游戏中的原样保存到该文件夹。 |
| `VICTORY_DUMP_PSO` | 文件夹路径 | 未设置 | 把两个未知主机着色器方法的首次调用写入该文件夹中的文件，供开发使用。 |
| `VICTORY_DXIL` | 指向 dxil.dll 的文件路径 | 最新 Windows SDK 自带的 | `victory translate --validate` 与测试中用于检查转换后着色器的 dxil.dll。游戏不使用此项。 |
| `VICTORY_EMIT_DUMP` | 文件夹路径 | off（未设置） | `victory translate` 与着色器测试的开发者工具：把转换后的着色器（配合 --list）以及首批验证器失败信息写入该文件夹。 |
| `VICTORY_EMIT_OUT` | 文件夹路径 | off（未设置） | `victory translate` 的开发者工具：把每个转换后着色器的 DXIL 写入该文件夹，以便用 dxc 检查。 |
| `VICTORY_EXIT_CHILD` | 由测试设置 | 未设置 | 仅供开发者测试使用。 |
| `VICTORY_FAIL_DUMP` | 文件夹路径 | off（未设置） | `victory translate` 的开发者工具：把每种转换失败原因对应的前 3 个着色器保存到该文件夹，以便离线处理。 |
| `VICTORY_FENCE_WAIT_MS` | ms 数 | 无限制（未设置） | 等待显卡超过这么多 ms 后以错误放弃。用于查找永远不会结束的等待；可能破坏游戏。 |
| `VICTORY_FFX_DLL` | 文件路径 | 未设置 | 仅供开发者测试：指定游戏的 FidelityFX 放大器 DLL；游戏不读取此项。 |
| `VICTORY_FRAMEGEN_CYCLE` | 呈现次数 | off（未设置） | 每隔这么多次呈现，按菜单方式在 2x、4x、off 和 6x 之间切换帧生成，用于测试切换。 |
| `VICTORY_FSR_PATH` | 1 = on | off（未设置） | 用于在 Series S 上对比放大器：在不使用 DLSS 的情况下，按 VICTORY_DLSS_MODE 的尺寸使用游戏自带 FidelityFX 放大。在不使用 DLSS 的 Series X 上略去此项。 |
| `VICTORY_GPU_LOAD_MS` | ms 数 | off（未设置） | 让游戏自身的 GPU 计时（原本几乎读不到数值）报告显卡每帧耗时这么多 ms。用于测试游戏的反应。 |
| `VICTORY_H` | 无 | 并非设置项 | 并非设置项：测试名称的一段片段（用于检查任意大小写的 VICTORY_Home 都能被保留）。不起任何作用。 |
| `VICTORY_HEAP_HOOKS_STRICT` | 1 = on | off（未设置） | 配合 VICTORY_HEAP_HOOKS：堆中出现没有任何钩子捕获的写入时，终止游戏，以找出遗漏的钩子。 |
| `VICTORY_HEAP_WINDOWS` | 文件路径 | 未设置 | 来自你自己游戏副本的代码字节文件，供开发者测试对照。 |
| `VICTORY_HOST_LOCK_CHILD` | 内部设置 | 未设置 | 仅供开发者测试使用。 |
| `VICTORY_HOST_MAX_WAVE` | lane 数，例如 32 | off（未设置） | `victory translate` 的开发者工具：按线程波 lane 数至多为该值的 GPU 转换着色器。 |
| `VICTORY_HOST_RDNA` | 1 = on（回放中 0 = off） | off：仅检测到 AMD RDNA 显卡时 | 按 AMD RDNA 显卡转换着色器。游戏运行中，1 强制在任意显卡上启用；在 `victory translate` 和回放中，它选用 AMD 形式供离线测试。 |
| `VICTORY_HOST_WAVE` | lane 数，例如 32 | 回放中为 64，其余情况未设置 | `victory translate` 与着色器回放的开发者工具：按线程波 lane 数至多为该值的 GPU 转换着色器。 |
| `VICTORY_HOT_AB` | 文件路径 | off（未设置） | 指定一个包含 VICTORY_NAME=value 行的文件；游戏运行中每秒重读一次，使部分设置可在运行中途切换，并在日志中对比其帧时间。只有部分设置受其控制。 |
| `VICTORY_HOT_TEST_NONE` | none（并非设置项） | off（未设置） | 仅在 VICTORY_HOT_AB 的自动化测试内部使用的名称。在游戏中不起任何作用。 |
| `VICTORY_HOT_TEST_X` | none（并非设置项） | off（未设置） | 仅在 VICTORY_HOT_AB 的自动化测试内部使用的名称。在游戏中不起任何作用。 |
| `VICTORY_HOT_TEST_Y` | none（并非设置项） | off（未设置） | 仅在 VICTORY_HOT_AB 的自动化测试内部使用的名称。在游戏中不起任何作用。 |
| `VICTORY_INPUT_RECORD` | 文件路径 | off（未设置） | 将手柄与键盘输入记录到文件，之后可用 VICTORY_INPUT_REPLAY 回放一条路线。用于可重复的测试运行。 |
| `VICTORY_INPUT_REPLAY` | 文件路径 | off（未设置） | 回放用 VICTORY_INPUT_RECORD 记录的输入，供无人值守的测试与基准测试运行。 |
| `VICTORY_KEYS` | seconds:key, ...（例如 5:Enter） | off（未设置） | 在启动后的指定时刻按键，无论窗口是否聚焦。用于脚本化测试运行。 |
| `VICTORY_KEYS_FILE` | 文件路径 | off（未设置） | 游戏运行期间按下写入该文件的按键（测试驱动程序追加行）。用于脚本化测试运行。 |
| `VICTORY_KEYS_FROM` | world | 从输入开始起算（未设置） | 设为 world 时，VICTORY_KEYS 中的时刻从游戏世界第一帧起算，而非从启动起算。 |
| `VICTORY_KNOWN_SHADERS` | 文件路径 | 未设置 | 开发者测试读取的已保存着色器缓存。 |
| `VICTORY_LAND_LEAVE` | 文件路径 | off（未设置） | 列出 GPU 写入从不回传的游戏内存范围的文件，由 VICTORY_LAND_READS 普查生成。清单错误会导致游戏显示旧数据。 |
| `VICTORY_MEMBENCH_STRICT` | 0、1（1 = on） | off（未设置） | 仅供内存基准测试：压力下本应释放的内存仍被持有时，测试失败。 |
| `VICTORY_MENU` | 无 | 并非设置项 | 并非设置项：F1 菜单保存自身选项所用 VICTORY_MENU_... 名称的前缀。 |
| `VICTORY_MENU_OPEN` | 0、1（1 = on） | off（未设置） | 游戏一启动就打开 F1 菜单。用于测试和菜单截图。 |
| `VICTORY_MESH_TEST` | skip、scissor、keep:&lt;hex digits>[:&lt;hex digits>] | off（未设置） | 用于找出哪次网格绘制让显卡挂起的实验：skip 不绘制任何内容，scissor 把每次绘制缩为一个像素，keep 只绘制着色器哈希以给定数字结尾的网格。 |
| `VICTORY_NAME` | none（并非设置项） | 未设置 | 并非真实设置项：文档与 VICTORY_HOT_AB 文件格式中任意设置名的占位符。 |
| `VICTORY_NEW` | 无 | 并非设置项 | 并非设置项：`--set` 测试中使用的虚构名称。不起任何作用。 |
| `VICTORY_NONE_SUCH` | none（并非设置项） | 未设置 | 仅在自动化测试内部使用的名称，代表一个从不设置的项。在游戏中不起任何作用。 |
| `VICTORY_PAD` | 无 | 并非设置项 | 并非设置项：`victory pads` 从 victory-settings.txt 读取的 VICTORY_PAD_... 名称（如 VICTORY_PAD_BUTTONS）的前缀。 |
| `VICTORY_PAD_SECONDS` | 秒数 | 20 | 开发者测试打印 PlayStation 手柄输入的时长。 |
| `VICTORY_PAIRS` | vs+ps,...（着色器名称片段） | off（未设置） | `victory translate` 的开发者工具：需要一起检查的着色器对（顶点+像素）。 |
| `VICTORY_PC_DXC` | 文件路径（dxc.exe） | 未设置（最新 Windows SDK 的 dxc.exe） | 对比转换后着色器的开发者测试所使用的 PC 着色器编译器。游玩时不使用。 |
| `VICTORY_POOL_HOOKS` | 1 | 未设置 | 代码中为游戏内存池钩子命名，但本构建中没有任何内容读取它。 |
| `VICTORY_PORT_DESCRIPTORS` | 1 | 未设置 | 仅在关于另一项目渲染器移植的代码注释中提及；本构建中没有任何内容读取它。 |
| `VICTORY_PORT_JOURNAL` | none（不读取） | 未设置 | 本构建不读取此项。这是另一个本分支对此处 VICTORY_HEAP_SYNC_AT_SUBMIT 所做之事使用的名称。 |
| `VICTORY_PROBE` | 文件夹路径 | 未设置 | 在显卡上试运行某文件夹中着色器的开发者工具。 |
| `VICTORY_READ_WATCH` | none（不读取） | 未设置 | 本构建不读取此项：仅在一份关于早前诊断运行的记录中提及，那次运行找到了游戏读取水面纹理的位置。 |
| `VICTORY_RECORD` | 文件夹路径 | off（未设置） | 把在显卡上回放一帧或多帧所需的一切记录到该文件夹（供 victory replay 和缺陷排查使用）。捕获时机由 VICTORY_RECORD_AT 设置。 |
| `VICTORY_RECORD_ALWAYS` | 0、1（1 = on） | off（未设置） | 配合 VICTORY_RECORD：从启动起就记录绘制列表，而不只在捕获前不久，用于记录远早于其运行的列表。 |
| `VICTORY_RECORD_AT` | 秒数，或 f 加帧号 | 未设置（文件夹中出现名为 go 的文件时） | 配合 VICTORY_RECORD：何时捕获：启动后多少秒，或某一帧号（f1200）。在文件夹中创建名为 go 的文件同样生效。 |
| `VICTORY_RECORD_FRAMES` | 帧数 | 1 | 配合 VICTORY_RECORD：捕获多少帧。 |
| `VICTORY_REF_PS` | 文件路径 | 未设置 | 着色器转换器开发者测试使用的已编译像素着色器文件。游玩时不使用。 |
| `VICTORY_REF_VS` | 文件路径 | 未设置 | 着色器转换器开发者测试使用的已编译顶点着色器文件。游玩时不使用。 |
| `VICTORY_RELAUNCHED_FROM` | 内部设置 | 未设置 | 并非设置项：程序自行重启时（例如 SAVE AND RESTART NOW）由程序设置，使新副本等待旧副本关闭。 |
| `VICTORY_REPLAY_GBV` | 设为即开 | off（未设置） | 仅供帧回放工具：开启显卡驱动的基于 GPU 的验证，检查每一次着色器访问。非常慢。 |
| `VICTORY_REPLAY_KEEP` | 文件路径 | off（未设置） | 仅供帧回放工具：列出资源编号的文件；只有这些资源加载其记录的内容。 |
| `VICTORY_REPLAY_LEAN` | 1 = on | off（未设置） | 仅供帧回放工具：配合 VICTORY_REPLAY_KEEP，只创建该文件中的资源（用于在其他厂商显卡上回放少量命令）。 |
| `VICTORY_REPLAY_PEEK` | 设为即开 | off（未设置） | 仅供帧回放工具：在回放与录制内容出现分歧的位置显示额外细节。 |
| `VICTORY_REPLAY_STEPS` | 一个数字 | off（未设置） | 仅供帧回放工具：分步运行回放的初始化，每一步都等待并记录，以找出另一张显卡停在哪一步。 |
| `VICTORY_REPLAY_VENDOR` | 十六进制厂商 ID（1002 = AMD） | off（未设置） | 仅供帧回放工具：在该厂商的第一张显卡上回放，而非录制帧时所用的显卡。 |
| `VICTORY_REQUIRE_HW_GPU` | 1 | 未设置 | 找不到合适显卡时，让开发者测试失败而非跳过。 |
| `VICTORY_SAVE_CHILD` | 文件夹路径（由测试设置） | 未设置 | 仅供存档的开发者测试使用。 |
| `VICTORY_SAVE_OP` | 由测试设置 | 未设置 | 仅供存档的开发者测试使用。 |
| `VICTORY_SAVE_STOP` | 步骤编号（由测试设置） | 未设置 | 仅供在中途停止存档的开发者测试使用，用于检查存档在崩溃后仍然完好。 |
| `VICTORY_SCRATCH_E2E_CHILD` | 由测试设置 | off（未设置） | 并非设置项：某个自动化测试内部使用。 |
| `VICTORY_SHADER_CENSUS` | 文件路径 | off（未设置） | 开发者工具：统计每个转换后着色器包含的内容，并把计数追加到该文件。 |
| `VICTORY_SHADER_ONLY` | 着色器哈希（16 位），逗号分隔 | off（未设置） | `victory shader` 的开发者工具：只查看带有这些哈希的着色器（即日志列出的那些）。 |
| `VICTORY_SHADER_SOURCE_HASH` | 构建时确定 | 构建时确定 | 并非设置项：程序构建时固定的数值，用作着色器缓存的键。 |
| `VICTORY_SHADER_SWITCHES` | 构建时确定 | 构建时确定 | 并非设置项：程序构建时固定的清单，列出着色器转换器读取的开关。 |
| `VICTORY_SKIP_PIPELINES` | 着色器哈希的逗号列表 | off（未设置） | 仅诊断版构建：跳过使用列出着色器的绘制，以找出是哪个着色器损坏画面。 |
| `VICTORY_SLOT_ORDER_COUNT` | 无 | 不读取 | 并非设置项：仅在代码注释中提及，是某次改动移植时遗漏的计数器。设置它不起任何作用。 |
| `VICTORY_TEST_D3D_DEBUG` | 设为即开 | off（未设置） | 并非面向玩家的设置：在 Direct3D 调试层下运行帧录制器的自动化测试。 |
| `VICTORY_TEST_DEBUG_LAYER` | 1 = on | off（未设置） | 并非面向玩家的设置：仅为单次 GPU 测试运行开启 Direct3D 调试层。 |
| `VICTORY_TEST_DRIVER_PSO_OOM` | 由测试设置 | off（未设置） | 并非设置项：某个自动化测试内部使用，用于在独立进程中运行自身。 |
| `VICTORY_TEST_DYNAMIC_SLOTS_CHILD` | 由测试设置 | off（未设置） | 并非设置项：某个自动化测试内部使用，用于在独立进程中运行自身。 |
| `VICTORY_TEST_FENCE_FAULT` | signal | 未设置 | 由面向特殊测试构建的开发者恢复测试脚本设置。游戏不读取此项。 |
| `VICTORY_TEST_HOST_TEXTURE_OOM` | 由测试设置 | off（未设置） | 并非设置项：某个自动化测试内部使用，用于在独立进程中运行自身。 |
| `VICTORY_TEST_IDLE_DRIVER_RETRY` | 由测试设置 | off（未设置） | 并非设置项：某个自动化测试内部使用，用于在独立进程中运行自身。 |
| `VICTORY_TEST_LOAD` | 线程数 | off（未设置） | 并非面向玩家的设置：测试启动这么多繁忙线程来占用 CPU。 |
| `VICTORY_TEST_PAGE_DIR` | 文件夹路径 | off（未设置） | 并非面向玩家的设置：部分内存测试放置其文件的磁盘文件夹。 |
| `VICTORY_TEST_PENDING_SAMPLED_COPY` | 由测试设置 | off（未设置） | 并非设置项：某个自动化测试内部使用，用于在独立进程中运行自身。 |
| `VICTORY_TEST_PLACE` | 1 = on | off（未设置） | 并非面向玩家的设置：允许某个测试把测试进程放置到 CPU 核心上。 |
| `VICTORY_TEST_PSO_DIR` | 文件夹路径 | off（未设置） | 并非面向玩家的设置：某个可选测试进行转换的已转储着色器文件夹。 |
| `VICTORY_TEST_REFUSE_MB` | MB 数 | 未设置 | 模拟 Windows 拒绝游戏首次按该大小预留内存，以测试恢复流程。仅供测试。 |
| `VICTORY_TEST_ROUNDS` | 一个数字 | 120 | 并非面向玩家的设置：某个内存测试运行多少轮。 |
| `VICTORY_TEST_TITLES` | 以 ; 分隔的文件夹路径 | 未设置 | 开发者工具用于测试平台代码的其他 Xbox Series 游戏。 |
| `VICTORY_TILES_TEST_CARD` | 1 = on | off（未设置） | 并非面向玩家的设置：在显卡而非软件适配器上运行分块纹理测试。 |
| `VICTORY_TITLE_PATCH` | &lt;rva>:&lt;old hex>:&lt;new hex>,... | off（未设置） | 开发者工具：游戏启动前对其代码施加的额外字节补丁。旧字节必须匹配，因此其他构建会被拒绝。 |
| `VICTORY_TRANSLATE_ONLY` | 着色器哈希前缀，逗号分隔 | off（未设置） | `victory translate` 的开发者工具：只转换带有这些哈希的着色器。 |
| `VICTORY_TRANSLATOR` | 构建时确定 | 构建时确定 | 并非设置项：程序构建时固定的数值，标识所用的着色器转换器；换新的转换器会清空着色器缓存。 |
| `VICTORY_TRAP_LOG` | 文件路径 | 未设置 | 仅供崩溃日志的开发者测试使用。 |
| `VICTORY_VIEW_LIMIT` | 槽位编号 | off（未设置） | `victory translate` 的开发者工具：按视图表上限为该值的 GPU 转换着色器。 |
| `VICTORY_WARM_LIBRARY_THREADS` | 1 到 16 | 8 | 仅配合 VICTORY_WARM_SHARED=1：多少个线程把构建好的管线存入共享管线库。 |
| `VICTORY_WARM_SECONDS` | 秒数 | off（未设置） | `victory translate --warm` 的开发者工具：经过这么多秒后停止接收新着色器；已完成的内容保留在缓存中。 |
| `VICTORY_WARM_SHARED` | 1 = on | off（未设置） | `victory warm --used` 把构建的内容存入管线库文件，并在不记录程序路径的情况下标记为完成，使程序的其他副本也可使用（基准测试）。 |
| `VICTORY_WARP` | 1 | 未设置 | 开发者测试在 Microsoft 软件渲染器（WARP）而非显卡上运行。 |
| `VICTORY_WINDOWS_BUILD` | Windows 内部版本号，例如 19045 | off：真实 Windows 版本 | 供测试：假装是该 Windows 版本，以尝试 Windows 10 路径（Direct3D 12 运行时检查与下载）。仅作为 `victory.exe` 启动时存在的变量生效。 |
| `VICTORY_WINDOW_OFFSCREEN` | 1 = on | off（未设置） | 供后台测试运行：游戏窗口保持在所有屏幕之外，不显示任务栏按钮，且从不获取焦点。 |
| `VICTORY_WRITE_SITES` | 文件路径 | off（未设置） | 开发工具：指定一个文件，记录游戏中写入受监视内存的代码位置；文件中的位置会被打补丁，新发现的位置也写入该文件。 |
| `VICTORY_X` | 无 | 并非设置项 | 并非设置项：`--set VICTORY_X=1` 中的占位符，演示如何在命令行传入任意设置。 |
| `VICTORY_XMA_REFERENCE` | 文件夹路径 | 未设置 | 音频解码器开发者测试所用的参考音频文件。 |
| `VICTORY_XMA_STREAMS` | 文件夹路径 | 未设置 | 音频解码器开发者测试所用的已保存音频流。 |
| `VICTORY_Y` | 无 | 并非设置项 | 并非设置项：脚本帮助文本中的示例名称。 |

</details>

## 汇聚自众多项目，并且每一个都亲自跑通

这个仓库并非来自一处，它今天所立足的基底，是长时间横向对比的终点，而不是工作的起点。我们在同一台 NVIDIA PC 上编译、运行并测量了许多项目：Leonida、[Marvisak 的 VIctory](https://github.com/Marvisak/VIctory)、[fxceless 的分支](https://github.com/fxceless/victory-fork)、[7900 XTX 分支](https://github.com/avatarmanz/VIctory-7900XTX)、[Belobug 的版本](https://github.com/Belobug/VIctory-Belobug-AMD)、[DexNom 的版本](https://github.com/DexNom/VIctory)、[CGBJ 的 cool_fox](https://github.com/codec-d/cool_fox)、Kelvaroq 的版本、Neptune、xcl（同一作品的另一个兼容层），最后是 [foxhound](https://github.com/readmet3xt-lab/foxhound)。在每一个上面，我们找出它在 RTX 显卡上卡住的原因，修复或绕过问题，测量结果，再把学到的东西带到下一个。发到这里的每一个 pull request，在合并之前都在同一张卡上编译并运行过。没有任何一个项目能独自走到这里，而选出跑得最好的基底，只是这项工作的结果之一。

<a id="what-this-fork-brings"></a>

### 本分支带来了什么

这里不是某一项修复，而是一长串：2026-11-26 至 2026-11-30 之间的 22 个发行版、801 个已合并的 pull request、在同一台 RTX PC 上数百次实测运行，并且每个故障都在下一次构建之前追查到根因。先看要点。下面每一组都可以点击展开。

- **一个文件即可游玩。** 把 `victory.exe` 放在 `game_scarlett_master.exe` 旁边，双击运行即可。无需编译，也不写入游戏目录：设置、存档、缓存和日志都在 `%LOCALAPPDATA%\victory` 下。
- **DLSS 与帧生成。** DLSS 放大可选模型与模式；DLSS 帧生成在 RTX 50 上为 2x 到 6x（RTX 40 上为 2x），可在游玩中切换。RTX 20、30 显卡以及不支持 DLSS 的显卡使用 AMD FSR 3 帧生成（2x）。
- **硬件光线追踪（DXR）。** 游戏的光线追踪阴影与光照通过 DXR 1.1 在显卡的 RT 核心上追踪：全部 14 个光线查询着色器。默认关闭，目前仍然很慢：RTX 5070 上原生 1440p 约 9-10 fps，关闭时为 17-18 fps。
- **F1 菜单与 F3 统计面板。** 所有设置集中在一个菜单里，改动即保存；面板显示 fps、帧时间、GPU 时间、绘制数、内存与显存。见 [F1 指南](#the-f1-menu-every-setting-explained) 与 [全部 VICTORY_ 设置](#every-victory_-setting)。
- **鼠标键盘**，可在 F1 中绑定按键；除 Xbox 手柄外，还支持 **PS4、PS5、Stadia 及杂牌 USB 手柄**。
- **存档分享。** F1 > EXPORT SAVE 把你的存档写成一个 zip；IMPORT SAVE 则装入别人的存档。你自己的设置永远不会被导出。
- **测得更快的帧率。** 在录制好的测试路线上、原生 1440p（RTX 5070，Series X 模式）：v2026.11.30.01 中从 15.7 提升到 17.5-18.4 fps，最低帧从 9 fps 提升到 13-16 fps。v2026.11.29.01 中，游玩时的光线追踪（配合 DLSS）从 9-14 fps 提升到 25+ fps。
- **预载着色器，保留缓存。** PRELOAD SHADERS 在游戏启动前构建其用到的着色器（上次测试中 125 秒构建 1,853 条管线）；更新时只删除新版本已无法读取的缓存文件。
- **在更多 PC 上能启动。** Windows 10、超宽屏、16:10 与 1080p 高度的显示器、双显卡 PC、自带 `D3D12` 文件夹的重打包版：上报的每一次启动崩溃都已追查到并修复。
- **来自社区的 801 个 pull request，每个在合并前都编译并运行过**，并保留原始 commits 合并，让每位贡献者都保留署名。

如发行说明所述，以下问题仍然存在：原生 1440p 下尚未达到 30 fps（测试路线上为 16-18 fps）；8 GB 显卡仍可能耗尽显存；部分 PC 上开启帧生成后，运行 4-20 分钟会出现“a host command list did not close”。

<details>
<summary><b>Rendering and picture fixes</b>（画面与渲染修复）</summary>

- **树木闪烁、褪色、闪光或消失。** 64 通道计算着色器在 32 通道 NVIDIA 显卡上被错误重写导致的闪烁：现在在其他重写覆盖不到的位置也做了精确折叠。树木褪色已修复，日光闪烁已修复（找回了一次合并中丢失的内存处理逻辑）；绘制现在会等待自己的着色器，而不是被跳过一帧；远处的树木和灌木也不再缺失。
- **单帧闪光**（树木眨眼、道路变色、阴影异常）：释放纹理槽位时的竞态条件。
- **移动时画面破碎**（透明斑块、重影叠像）：某个区域流式载入时，描述符槽位耗尽导致绘制中断。现在槽位从 262,144 增加到 393,216，测试行走路线上没有任何绘制被丢弃。
- **玻璃、光泽表面与角色身上的块状瑕疵**：默认关闭渲染目标别名化。
- **头部与面部。** 不再出现头部破损或缺失、头发被画成圆锥、脸上只剩眼睛和牙齿、眼睛牙齿悬浮，或脸上出现彩色方块（“彩纸”）。
- **超宽屏显示器**：屏幕约 74% 处不再有接缝，也没有拖影的半个头。所有显示器上输出均为 2560x1440（`VICTORY_NATIVE_WIDE=1` 会尝试适配显示器的形状）。
- **水面与天空。** 开阔水面上船只周围、沿岸和桥下不再有暗块，地平线处没有暗色色块，水下着色器重新可以翻译，过场切换后云层中不再出现晴朗天空的方块，纸张与眼睛也不再偏洋红色。
- **纹理。** 纹理载入期间用对应类型的灰色占位替代黑色；BC7 颜色已修复；受光纸张上没有紫色斑块；阴影墙壁、皮肤和衣物上没有白色点阵；远处建筑不再发黑；载具面板、车漆和贴花不再缺失；8 GB 显卡上的绿色或黑色纹理已修复。
- **大量着色器翻译修复**（主机指令降级、32 通道重写做到精确、两种主机的纹理布局都得到处理）：错误或缺失的效果更少。
- **接近主机水平的纹理渲染与光照**，自 v2026.11.27.8 起生效，代价是刻意牺牲了一些 fps。

</details>

<details>
<summary><b>Crashes and start-up failures</b>（崩溃与启动失败）</summary>

- **Windows 10。** 此前只有 fps 一行的黑屏，启动一秒后退出。它自带的 Direct3D 12 对翻译后的着色器来说过旧，因此首次启动会提议安装微软较新的运行时（约 22 MB，微软签名）；`victory.exe get-d3d12` 可手动获取。
- **0x887E0003，“D3D12 SDK version configuration ... invalid”**：Direct3D 12 只在 exe 选定版本之后才加载，因此重打包版的 1.618 或 1.620 `D3D12` 文件夹可以使用，没有该文件夹也一样。
- **显示器形状。** 超宽屏、4K、16:10、笔记本屏幕，以及高度不足 1440 行的显示器，启动时不再崩溃或出现白窗。
- 加载画面后出现 **“Failed to allocate upload buffer”**：光线追踪所需的内存范围在 exe 启动时即预留。
- **内存持续增长直到 PC 耗尽**：同一视图每次被重写时，不再新建一条表记录。
- **启动时 6.5 GB 预留被拒绝**（os error 8）：先预留该范围中的 8 GB，再释放以供重试。部分 PC 上启动后不久崩溃：现在在 4 GB 以下保留 512 MB 空闲给游戏。
- **帧生成崩溃**：关闭 DLSS 时使用 FSR 3 帧生成，游戏几秒后即关闭，因此现在要求开启 DLSS 放大，菜单中也有说明。拒绝支持 DLSS 的驱动会在本次运行中关闭 DLSS 与帧生成，而不是崩溃。Series S 在 DLAA 下不再卡在启动处。
- **其他小修复**：命令列表关闭时错误更少；小型分配失败不再终止游戏；路径为空的文件不再导致崩溃；单个着色器失败不再中断预载；加载器、异步调用、任务队列、页映射和音频堆也有诸多修复。

</details>

<details>
<summary><b>Speed</b>（速度）</summary>

- **每帧 CPU 工作量更少。** 一帧的大部分工作都在把游戏工作准备给显卡的那个线程上，其中很大一部分是跟踪游戏写入了哪些内存。数十个 pull request 对其做了精简：加锁更少、向 Windows 查询更少（一个被拒绝的内存范围此前每帧被查询约 385 次）；1 KiB 以下的拷贝快 3-4 倍；小型拷贝分散到多个线程；GPU 等待范围更窄；显卡拷贝只在被写入过的位置做比较。
- **室内掉帧**：曾让部分房间掉到 4-8 fps 的粒子光照着色器，现在在 NVIDIA 上正常运行。
- **16 GB 内存的 PC**：一项会在这类机器上自行开启、代价 7-8% 的设置已关闭。
- **游戏窗口在前台时找回约 2 fps**：帧准备好即呈现（`VICTORY_TEARING=0` 可关闭此项）。
- **启动不再只有 14 fps**：不开帧生成的启动也能以全速运行，首次运行同样如此。
- **长时间游玩**不再越玩越慢。
- **不开 DLSS 的 Series S** 保留游戏自带放大器：RTX 3090 Ti 上序章牢房为 28.5 到 30.9 fps；其自带 TAA 在 RTX 3060 上提升 16%。
- **混合架构与 V-Cache CPU**：游戏线程优先安排到快核上。V-Cache 归属仍为可选开启，因为它在某颗 CPU 上代价达 28%。
- **解除游戏自带的 30 fps 帧间隔限制**，默认不限帧率（F1 FRAME RATE CAP 可设定上限）。

</details>

<details>
<summary><b>Frame generation and upscaling</b>（帧生成与放大）</summary>

- **DLSS Super Resolution** 替代游戏自带放大器，可选模式与模型（DLSS MODEL AUTO 按各模式选取 NVIDIA 推荐项）。
- **DLSS 帧生成 2x 到 6x**：若启动时已开启，或通过 `-FrameGenReady` 准备就绪，即可在游玩中切换。其交换链在 RTX 50 上按 3x-6x 预留尺寸；显卡内存会重新分配，使显存占满的 12 GB 卡上也有空间。帧生成卡在每次呈现仅一帧的情况可以自行恢复。
- **AMD FSR 3 帧生成**（2x），面向 RTX 20、30 及不支持 DLSS 的显卡；交给它的画面不含 HUD，避免 HUD 与字幕重复显示。在会用到它的场合提供 AMD 文件下载。AMD 上的 FSR 4 帧生成作为试验项加入。
- **MFG Unlocker**（第三方模组）作为 F1 选项：从其自身 GitHub 下载，对照作者公布的哈希校验，并在 NVIDIA 帧生成之前加载。
- **启动提示**会说明你的显卡运行哪一种帧生成；若处于关闭状态，也会说明原因。RTX 工作站显卡按型号识别。
- **Reflex 低延迟仅在帧生成开启时启用**（帧生成就绪但关闭时为 +7%）。
- **Series S 画面尺寸**（F1 中）：1920x1080（DLAA）、1280x720（游戏默认）、1113x626、960x540 与 640x360。
- **fps 一行**：显示渲染帧数；开启帧生成时另显示呈现帧数（`FPS: 28.4  FG: 170.4`）。

</details>

<details>
<summary><b>Lighting and ray tracing</b>（光照与光线追踪）</summary>

- **硬件光线追踪（DXR 1.1）**：`VICTORY_HW_RT=1`，或 RAY TRACING > HARDWARE。开启时树木和角色光照逐帧在受光与阴影间切换的问题，已在发行前修复。F3 面板会显示当前运行的光线追踪类型：硬件、软件或关闭。
- **软件光线追踪快得多**：游玩时从 9-14 fps 提升到 25+ fps。
- **光线不再打在尚未构建的内容上**（不再有紫色植物）；没有结构的阴影光线按被遮挡处理，而非被照亮。
- **无光线追踪时的光照**：LIGHT ESTIMATE、GRAY SHADOW LIFT（实时）、NEUTRAL PROBE LIGHT、REFLECTION ESTIMATE 与 FOG CAP 补足光线追踪本应照亮的部分。见 [F1 指南中的 LIGHTING](#lighting)。
- **黑色斑块与白色噪点**：着色器产生的异常数值会被清除，避免模糊与放大器将其扩散成片；地面上不再有白色噪点。
- **水面光照**（按水深为水面打光）作为开关：它在 32 通道显卡上每帧约耗 15 ms 显卡时间，部分显卡上还会出现暗块，因此默认关闭。
- **镜面**能获得周围的光照。

</details>

<details>
<summary><b>Memory and VRAM</b>（内存与显存）</summary>

- **不再使用的纹理槽位会归还**，旧的命令分配器被替换，小型缓冲区共享显卡内存：内存与显存占用更低。
- **显卡占满时**：先显示较小的纹理层级而非空白；上传失败会重试；显卡预算中保留 512 MB 不存放纹理拷贝；长时间运行中释放无人使用的拷贝。
- **8 GB 显卡**：内存占用更低，屏幕上的纹理优先；按需优先保留渲染目标驻留（`VICTORY_RESIDENCY_PRIORITY=1`）。在这类卡上建议使用 Series S 配置档游玩。
- **内存不足的 PC**：页面文件仍可增长时不再误报内存紧张；16 GB PC 上阈值窗口更细（显卡占用内存从 6.0 GB 降到 5.2 GB）；多余拷贝保留在被需要的位置。
- **C 盘满了？** `setx VICTORY_HOME D:\victory` 可把设置、存档、缓存、日志和下载文件移到其他盘。
- F1 中的 **VIDEO MEMORY LIMIT** 设定游戏目标使用的显存上限。

</details>

<details>
<summary><b>Input, controls and mouse/keyboard</b>（输入、操控与鼠标键盘）</summary>

- **鼠标键盘**：鼠标控制视角，WASD 移动，左键射击，右键瞄准，F 进出载具（键盘操作用你的绑定）；鼠标滚轮可绑定；LT 与 RT 可同时映射到鼠标按键；地图可用鼠标拖动与缩放。
- **F1 中的按键绑定**：选中一行，按下对应按键即可。保存到 `%LOCALAPPDATA%\victory\bindings.ini`，立即生效。F1 打开时鼠标处于自由状态，不会操控游戏。
- **手柄**：DualSense 与 DualSense Edge；DualShock 4 支持 USB、蓝牙或索尼适配器，带震动；Stadia 手柄；杂牌 USB 手柄（`victory pads` 可显示其按键）。鼠标键盘不再隐藏手柄提示。
- **按键提示**：接手柄时显示 Xbox 按键，用鼠标键盘时显示按键，跟随 F1 设置。
- **握着手柄时屏幕保持常亮**：此前手柄不计为 Windows 活动，因此整个运行期间都会保持显示请求。
- **窗口**：无边框全屏（Alt+Enter 亦可）；英文键盘选项；鼠标捕获；窗口图标取自你自己的安装；标题栏跟随深色或浅色主题。
- **F1 可用鼠标操作**，也可选择用手柄操作。

</details>

<details>
<summary><b>Menus, stats panel and tools</b>（菜单、统计面板与工具）</summary>

- **F1 菜单**：改动即保存；含 SAVE AND RESTART NOW、SAVE AND CLOSE GAME；每行有一行说明，一行“是什么限制了 fps”；另有 PRELOAD SHADERS、CLEAR SHADER CACHE、RESET、EXPORT SAVE 与 IMPORT SAVE。从这里重启会保留游戏启动时所用的选项。
- **F3 统计面板**：帧率与帧时间、帧生成下的呈现帧数、GPU 时间、绘制数、内存、显存、CPU 占用、可用内存，以及两分钟曲线图；数据在独立线程上采集。
- **下个发行版已在主线**：抗锯齿的 F1 菜单与更精简的 F3 面板；菜单分页并带预设（[F1 指南](#the-f1-menu-every-setting-explained)中有说明）。
- **模组文件夹**：`%LOCALAPPDATA%\victory\mods` 下的每个 DLL 都会在启动时加载。
- **命令行工具**：`victory.exe play --help`、`preload`、`get-fsr`、`get-d3d12` 与 `get-mfg`。
- **面向测试者**：控制器录制与回放（`VICTORY_INPUT_RECORD`、`VICTORY_INPUT_REPLAY`）；日志中输出帧时间百分位；许多诊断开关列在 [全部 VICTORY_ 设置](#every-victory_-setting) 下。

</details>

<details>
<summary><b>Startup, shaders and caches</b>（启动、着色器与缓存）</summary>

- **PRELOAD SHADERS**（F1，或 `victory.exe preload`）：在游戏启动画面上方显示进度窗口与真实总数。不再需要跑两三次：提前结束的辅助任务会重试，最多 5 轮。
- **预载会构建全部应构建的内容。** 一次崩溃运行留下的残缺清单曾让它只构建 4 条管线而非 88,563 条；已修复。每个新版本的首次启动都会运行，无论帧生成开启与否。
- **更新之间保留缓存**：只删除新版本无法读取的文件（测试中为 230 MB 旧翻译着色器）；保留游戏已知的 83,556 条管线清单；改动某项设置只重建受其影响的管线。`VICTORY_KEEP_OLD_SHADERS=1` 会保留旧文件。
- **管线编译时停顿更短**；因内存不足被拒绝的管线会再次请求。驱动能重新找到已保存的管线，首个 3D 帧处的停顿也更短。
- **双显卡**：游戏运行在显示器所接的那张显卡上，预载缓存按显卡分别保存。
- **游戏运行前的检查**：包内压缩档、缺失的游戏文件（逐一列出），以及运行显卡的着色器模型。
- **借助 Windows 文件缓存加快加载**；开场动画可跳过（`VICTORY_SKIP_BINK`）。

</details>

<details>
<summary><b>Sound, game systems and Linux</b>（声音、游戏系统与 Linux）</summary>

- **电话、电视与混响都能听到**：游戏的音频卷积得到计算。XMA 音频解码更快。
- **DirectStorage、文件与系统调用**：诸多修复，使游戏发出的主机调用表现与主机上一致。
- **Linux 与 Proton**：修复与文档；无需 PowerShell 即可获取 NVIDIA 文件；为 Wine 修复文件后备内存与编译器问题。

</details>

<details>
<summary><b>Releases and launcher</b>（发行版与启动器）</summary>

- **迄今 22 个单 exe 发行版**，每个都从打了标签的 commit 构建，附 SHA-256，以及变更内容、测试方式（录制路线逐帧核对）和尚存问题的说明。测试中破坏了功能的 pull request 被重新关闭，并在说明中按名列出。
- **AMD 的文件来自 AMD**：首次启动询问一次（约 30 MB），校验其签名；选“否”游戏照样运行。它们的许可协议不允许仓库携带这些文件。`Get-AMD-FSR.cmd` 为你自己编译的版本做同样的事。
- **源码编译版本**：`victory.exe play` 以与发布版相同的着色器设置启动，因此可复用预载缓存。Steam 中添加 `victory.exe`，启动选项填 `play "<path to game_scarlett_master.exe>"`。
- **反馈问题**：每个发行版都说明应附上哪两份日志及其位置。

</details>

<details>
<summary><b>Project and community</b>（项目与社区）</summary>

- **每个 pull request 合并前都编译并运行过**，并保留原始 commits 合并，绝不压缩，让每位贡献者保留署名。发行说明中逐一列出。
- **每个 pull request 与推送都跑 CI**（`ci.yml`）：常规构建与诊断构建上 clippy 将警告视为错误，并运行全部测试，包括“游戏内容绝不能被提交”的检查。
- **索要日志**（`needs-logs.yml`）：未附日志的 issue 会收到回复，说明应附哪两份日志及位置。作者补充后移除标签；需要日志却始终未附的 issue 在 12 小时后关闭。
- **清除诈骗与求游戏帖**：`spam.yml` 删除虚假的“PC 版下载”指南和带恶意软件的“崩溃修复”；`game-requests.yml` 删除询问游戏获取途径的帖子，并说明原因。
- **按标题打标签**（`title-labels.yml`）：标题开头的 `[tags]` 会转为标签。
- **Issue 表单**：崩溃、画面问题、性能、功能请求与测试报告各一份，另有 pull request 模板和简短的 `CONTRIBUTING.md`。
- **`AGENTS.md` 中的编码代理规则**：先搜索全部 issue 与 pull request；与已有完全重复时在其下补充，而非新开；标签必须准确；每次 `main` 更新后重读规则；不再相关的自有 issue 与 pull request 自行关闭。
- **重复清理**：43 个完全重复的 issue 已关闭，并指向其重复的原 issue。

</details>

<details>
<summary><b>Earlier work, before the 2026-11-26 base</b>（2026-11-26 基底之前的早期工作）</summary>

在本分支换到当前基底之前，同样的工作投入了上面其他代码库。延续下来的部分已在上面各组中；其余内容保留在本仓库历史里，待当前基底确有需要时再移植过来。

- **NVIDIA 上绘制不再被跳过**：NVIDIA 把视图堆上限压在游戏请求量之下，每帧有数千次绘制被丢弃。描述符槽位池经过重做，直到几乎没有绘制被丢弃。
- **Series S 上的菜单、加载画面与字幕**（此前全黑）以及 **会动的面部**，已在这类显卡上跑通。
- **发白、起雾的房间原因查明**：游戏的光线追踪在结构构建器关闭的状态下运行，因此每条光线都打空。构建器已被改到 NVIDIA 上运行，为此丢弃的绘制从每帧数千次降到一次。
- **开场视频不再闪烁**：此前其帧顺序错乱。
- **内存比较移到显卡上**：在当时的基底上从 11 fps 提升到约 22 fps。当前基底本身也是经测量选出的：同样的房间在更高分辨率下从 15-17 fps 提升到 26-30 fps。

</details>

迄今已有 261 位贡献者的 801 个 pull request 合并（截至 2026-11-30）：[完整列表](https://github.com/trustno1-coder/VIctory-NVIDIA/pulls?q=is%3Apr+is%3Amerged)。

### 2026-11-26 之后的基底：foxhound

2026-11-26，本分支切换到 [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound)（`02fc18a`，GPL-3.0-or-later）。在同一台 PC 上，它以更高分辨率运行同样的房间，帧率接近本分支此前水平的两倍，因此现在以其代码树为基底、保留其历史，本分支自身的新增内容叠加其上。它的测量结果见 [docs/findings.md](docs/findings.md)。

foxhound 带来了：

- 原生 2560x1440 的 Series X 配置档；
- 通过 NVIDIA Streamline 接入 DLSS Super Resolution 与 DLSS Frame Generation，游戏运行时加载（编译无需任何 NVIDIA 组件）；
- 以间接光与反射估算替代该作的光线追踪；场景切换时停顿更少。

本分支在其之上新增的内容见上文 [本分支带来了什么](#what-this-fork-brings)。

## 当前状态

测试环境为一台 PC：Windows 11、Ryzen 7 9800X3D、64 GB 内存、**GeForce RTX 5070 12 GB**；该作 Xbox Series 版本 v1.0.2.1，Series X 配置档，2560x1440 输出，DLSS Quality。帧率为本兼容层自身统计，场景为开场房间。

| | |
| --- | --- |
| 开场房间 | 大多每秒渲染 26-30 帧（每帧 33-38 ms） |
| 帧生成 | 在其之上 2x 到 6x：按 Streamline 自身计数，每渲染一帧分别恰好呈现 2、4、6 帧 |
| 设备丢失、崩溃 | 实测运行中均无 |
| 采用此基底之前（Series S，DLSS 从 720p 到 1080p） | 同样的房间每秒 15-17 帧 |

foxhound 在 RTX 4070 SUPER 上的自测结果见它的 README。

已知问题：

- **没有光线追踪。** 该作自带的光线追踪处于关闭状态（`VICTORY_BVH_BUILDER=1`，或菜单中的 RAY TRACING，可开启：在此基底上很慢且画面异常）。间接光与反射由估算替代。
- **帧生成需要显存空间。** 兼容层会按预算把显卡填满纹理；启动即开启帧生成时，启动器会预留五分之一预算（仅就绪未开启时略少），因此少数纹理可能晚到。在显存已满的 12 GB 卡上从菜单开启，仍可能提示内存超出预算；之后仍会运行，但可能不够平稳。
- **仅在游戏窗口处于焦点时才生成帧**，并且改动后约一秒才生效。
- **每个新构建的首次运行会卡顿**，期间驱动在编译管线（foxhound 的 README 中 *Warming up* 一节说明了如何提前生成）。
- “SAVE AND RESTART NOW”可能留下没有窗口的旧游戏进程；PC 重启后才会清除。
- foxhound 列出的问题（遗漏的热浪扰动通道、过场动画中的卡顿）在此同样存在。

<a id="how-to-run-it"></a>

## 如何运行

需要 Windows 10 或 11（x64）、支持 AVX2 的 CPU、32 GB 或以上内存、一块 SSD、一张驱动较新的 NVIDIA GeForce RTX 显卡（帧生成需 RTX 40 或更新，并开启硬件加速 GPU 计划；超过 2x 需要 RTX 50）、[Rust](https://rustup.rs)（工具链版本已锁定）、带“Desktop development with C++”的 Visual Studio Build Tools，以及**你自己转储**的该作 Xbox Series 版本 v1.0.2.1（含 `game_scarlett_master.exe` 的文件夹）。

转换后的着色器需要支持着色器模型 6.6 且具备直接索引描述符堆的 D3D12 运行时与 GPU 驱动。用网格着色器绘制的部分场景还需要 GPU 支持（`D3D12_OPTIONS7`）。GeForce RTX 20 系列及以后具备这一特性；即使安装了 Agility SDK，GeForce GTX 10 系列显卡也不支持。

```powershell
git clone https://github.com/trustno1-coder/VIctory-NVIDIA
cd VIctory-NVIDIA
copy victory.example.toml victory.toml      # 然后把 game_dir 设为你自己转储的文件夹，位于本仓库之外
cargo build --release -p victory --bin victory
.\Get-D3D12.cmd                              # 仅需一次，仅限 Windows 10：微软较新的 Direct3D 12 运行时，约 22 MB
.\target\release\victory.exe play "D:\Games\MyDump\game_scarlett_master.exe"
```

首次启动会构建并编译全部着色器（几分钟，每个版本一次）。`victory.exe play` 就是启动器：它接收游戏路径，读取 F1 菜单写下的同一份 `victory-settings.txt`；帧生成需要 AMD 的 FSR 3 组件而本机没有时，会问一次是否从 AMD 的 GitHub 下载（约 30 MB，也可以 `victory.exe get-fsr` 手动做）。

脚本会读取 F1 设置：若设置了 `VICTORY_HOME`，从其中的 `victory-settings.txt` 读取；默认则从仓库文件夹读取。把该文件重命名即可恢复脚本默认值。要切换到全屏，先启动游戏，再在另一个窗口运行 `.\scripts\fullscreen.ps1`。Alt+Enter 切换无边框全屏；不使用独占全屏。启动器会在启动时打印日志路径。运行 `victory.exe config` 可查看当前存档目录。

`Play-MyRig.cmd`（`scripts\play-rig.ps1`）是 `victory.exe play` 的包装脚本，会先检查这台 PC（提交内存余量、残留的游戏进程、大小核、显卡显存），再据此选择设置。它的 `-Summary` 选项把一次运行的日志整理成帧率、卡顿和内存数据，便于对比不同设置。详见 [docs/rig-launcher.md](docs/rig-launcher.md)。

如果菜单能打开，但加载场景时游戏关闭，请参阅 [Windows 内存排错指南](docs/windows-memory.md)。其中说明了如何检查 32 GB 内存的系统或 8 GB 显存显卡上的内存情况。

## 工作原理与发现

- [docs/troubleshooting.md](docs/troubleshooting.md)：常见错误及应对方法。
- [docs/architecture.md](docs/architecture.md)：本兼容层的组成部分。
- [docs/findings.md](docs/findings.md)：各项选择背后的实测数据。
- [docs/unified-memory-classes.md](docs/unified-memory-classes.md)：按内存类别回传（可选开关，跳过回传该作不读取的内容）。
- [docs/linux-proton.md](docs/linux-proton.md)：在 Linux 上编译以及在 Proton 下首次运行（实验性）。
- [docs/fork-ray-tracing.md](docs/fork-ray-tracing.md)：该作的光线追踪与光线估算。
- [docs/asset-policy.md](docs/asset-policy.md)：本仓库允许与不允许包含的内容。
- [docs/crash-addresses.md](docs/crash-addresses.md)：按 `crashes.log` 中地址整理的最常见停机情况，以及各自已知的信息。

## 致谢

本仓库是建立在他人成果之上的一棵代码树，只在其上做了少量改动；历史记录予以保留。

- **[foxhound](https://github.com/readmet3xt-lab/foxhound)**，来自 readmet3xt-lab：自 2026-11-26 起本分支的基座，并经由它：
- **[VIctory](https://github.com/Marvisak/VIctory)**，来自 Marvisak 及其贡献者：加载器、运行时服务、Direct3D 12 后端以及着色器重编译器。
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**、**[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**、**[codec-d/cool_fox](https://github.com/codec-d/cool_fox)**、**[DexNom/VIctory](https://github.com/DexNom/VIctory)**、**[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)**，以及 foxhound 的 README 中列出的其他项目。
- 迁移之前向本分支提交过 pull request 的所有人；那些工作保留在历史记录中，位于当时还是 `main` 的分支上。
- 在 [discussion #520](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/520) 中用各自的存档测试存档共享（F1 > EXPORT SAVE / IMPORT SAVE）：[DueTonight](https://github.com/DueTonight) 与 [mikan123pro](https://github.com/mikan123pro)。
- NVIDIA Streamline、DLSS 与 Reflex 归 NVIDIA 所有；运行时从你提供的文件夹加载。
- 本分支的大量代码借助 [Claude Code](https://claude.com/claude-code) 编写。

## 许可

GPL-3.0-or-later，与 VIctory 和 foxhound 一致。见 [LICENSE](LICENSE)；唯一不在此许可范围内的文件在 [docs/asset-policy.md](docs/asset-policy.md) 中列明。
