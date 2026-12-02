# 本仓库改动了什么

本仓库是 **[岛仔 Daozai](https://github.com/Renly1994/xiaotang-daozai)** 的第三方修改版。
原作者：[@Renly1994](https://github.com/Renly1994)（小唐的Token and Daozai contributors）。
改动基于上游 **v0.6.72**，只做功能性新增，没有删改原有功能。

---

## 一句话概括

在面板顶栏齿轮右边加了一个「系统功能」按钮，点开是 4 行 5 列共 20 个系统工具，其中电源类动作带二次确认。

## 具体改动

### 1. 新增 `src/sys_actions.rs`

20 个入口的动作表，统一用 `ShellExecuteW` 调用：

| 行 | 项目 |
|---|---|
| 1 | 此电脑 · 文件资源管理器 · 命令提示符 · 记事本 · 计算器 |
| 2 | 画图 · 截图工具 · 任务管理器 · 设置 · 控制面板 |
| 3 | 磁盘管理 · 设备管理器 · 服务 · 网络连接 · 注册表 |
| 4 | 远程桌面 · **锁定** · **睡眠** · **重启** · **关机** |

- 文件关联和 UAC 提权交给系统外壳，不自己拼命令；
- 返回值 >32 视为成功，5 / 31 / 1223（拒绝或用户取消）也当正常取消，不弹错误；
- `lock` / `sleep` / `restart` / `shutdown` 四项标记为电源动作，界面上用橙色区分。

### 2. 顶栏新按钮（`src/app.rs::header_controls`）

- 齿轮位置不动（`380–408`，中心 394）；
- 新按钮在 `414–442`，中心 428，图标是四宫格 `paint::apps`；
- 玻璃模式下走 `glass_disc`，普通模式是悬停光圈，左右停靠时用 `edge_control` 淡出。

<img src="docs/screenshots/01-entry.png" width="900" alt="顶栏齿轮右边的四宫格按钮" />

### 3. 面板加宽 34px

`PW` 从 `419` 改成 `453`。

原因：顶栏原本已经被天气、额度、置物架、Codex、插件键盘这些按键占满，把齿轮左移会把图钉和音乐胶囊挤出去，
所以选择把岛体加宽。常驻条同步变宽，其余元素坐标未动。

### 4. 网格浮层（`draw_sys_menu`）

- 整块 `sys-surface` 先吃下点击，避免漏到它下面的翻页箭头（正好在 x=432）和音量条上；
- 标题「系统功能」+ 右上关闭钮，`Esc` 也能退；
- 底色用不透明色。原方案用 `island_overlay_fill()`，但玻璃模式下它自带 alpha，
  下层页面的「暂无音乐」「上一首/播放/下一首」会透上来，叠几层都压不住，改成直接铺不透明色；
- `sys_ink()` 按底色亮度自动切换文字色，浅色玻璃皮肤下白字不会糊掉。

<img src="docs/screenshots/02-grid.png" width="900" alt="系统功能网格：四行五列" />

### 5. 电源二次确认（`draw_sys_confirm`）

锁定 / 睡眠 / 重启 / 关机点了先停在确认页，取消回网格，确认才发命令。未确认前不会有任何动作。

<img src="docs/screenshots/03-confirm.png" width="900" alt="关机二次确认页" />

### 6. 串联

`Cmd::Sys(&'static str)` → `main.rs` → `sys_actions::launch()`；面板收起时 `sys_menu` / `sys_ask` 一并重置。

## 测试

新增 `ui_tests::system_tools_button_opens_grid_and_confirms_power`，验证：齿轮仍开设置、新按钮开网格且不开设置、
点「计算器」发出 `Cmd::Sys("calc")` 并收起、关机先进入确认、取消不发命令、再确认才发 `Cmd::Sys("shutdown")`。

因 `PW` 变宽，连带调整了 15 处右侧翻页箭头坐标（`398 → 432`）和 3 个布局测试。

不带插件特性时全量结果 **1589 passed / 7 failed**，7 个失败均为改动前就存在的环境性失败
（`layered` 内存、`tray` 缺 rc.exe、`mail_manage_ui`、`messenger`、`music_volume`、`quota_ui`、`system::avoidance`），
与上游基线（1586 passed / 9 failed）对比无新增失败。

## 构建

```bash
cargo build --release --features sdk-js,sdk-material --bin daozai
```

`--features sdk-js,sdk-material` 不能省：插件子系统（集市、插件页、插件快捷键）全在 `sdk-js` 开关后面，
漏掉会编出一个没有插件的精简版。

## 许可

上游为 MIT。本修改版同样以 MIT 发布，保留原作者版权声明，并在 `LICENSE` 中追加了修改部分的版权行。
