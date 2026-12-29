# Changelog

## 1.1.1

- Fixed: panel export with KiCad 11 boards stacked every copy's footprints on the original board, because KiCad 11 stores a footprint position as `(transform (translate x y) (rotate a) (scale sx sy))` instead of `(at x y angle)`; both forms are now shifted and rotated, so each copy gets its own footprints (and references like `R1_2`)
- Fixed: cutouts (Edge.Cuts) inside footprints now follow the KiCad 11 `transform` placement when the outline is read
- Settings dialog now shows the plugin version; release packages are named with the version (`kipanel-<version>-pcm-<platform>.zip`)

## 1.1.0

- 3D 预览新增与 KiCad 3D 查看器一致的元件显示开关：通孔 / 贴片 / 虚拟（虚设）/ POS 文件外 / DNP 模型，可单独隐藏或一键全部显示/隐藏；支持同一封装属于多个类别（如贴片 + DNP）
- 新增圆形 PCB 板拼版支持：自动识别圆形 Edge.Cuts，在每块板四边中心生成连接桥（含鼠标咬合/断裂线），V-cut 模式自动补连接桥，保证拼版轮廓连通
- 状态栏显示圆形板直径，并给出圆形板间距与连接桥宽度提示
- 右上角新增设置齿轮按钮，支持界面语言：跟随系统（默认）/ 中文 / English，偏好全局保存并即时生效
- 加载系统 CJK 与符号字体回退，修复中文及 ✔/⚠/⚙/●/○ 显示为方框的问题；3D 元件开关改为字体通用的 ●/○ 标记
- 3D 元件显示控件改为右上角竖向排列，支持一键折叠为小标签（避免遮挡预览），折叠状态全局记忆；折叠时仍提示当前隐藏的类别数

## 1.0.1

- Fixed: panels exported with a board rotation other than 0° could not be opened in KiCad ("Expecting ')'") when the board contained vias

## 1.0.0

First stable release.

### Panel

- Grid layout with rows, columns, spacing and board rotation in 90° steps; optional 180° flip of every second column or row, alternating spacing, backbones
- Rails top/bottom or left/right, or a full frame; minimum and maximum panel size; chamfered or rounded panel corners; copper fill on the rails
- Separation by V-cut, tabs with mousebites, or tabs only; tabs by count or by distance, rounded inner corners for the router
- Tooling holes, fiducials and up to four panel texts with placeholders
- Presets for common combinations

### Preview

- Live 2D preview; hovering a setting highlights what it affects
- 3D preview of the panel with the components, copper and silkscreen of the board, in the colours of KiCad's 3D viewer
- Live checks with a **Fix automatically** button that lists its changes and can be undone

### Export

- Writes a new `.kicad_pcb`; the original board is never modified
- Fresh UUIDs and separate nets per board copy, optional unique references, V-cut lines on a selectable layer
- After export: design rule check with the findings marked in the preview, 3D picture, 3D model (STEP, GLB, STL, PLY, VRML, BREP, XAO)
- Settings are saved per board as `<board>.kipanel.json`

### Platforms

- Windows, Linux and macOS (Apple Silicon) packages for KiCad's Plugin and Content Manager, KiCad 9.0 or newer
