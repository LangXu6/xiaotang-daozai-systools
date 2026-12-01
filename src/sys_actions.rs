//! 系统功能：20 个 Windows 快捷入口，动作表沿用系统面板（sys-panel）。
//!
//! 统一走 `ShellExecuteW`，让文件关联、UAC 提权、`.msc` 控制台都由外壳处理，
//! 这里只负责把动作名翻译成「可执行文件 + 参数」。

/// 电源类动作：点了会立刻中断当前工作，需要二次确认。
pub struct Item {
    pub key: &'static str,
    /// 网格里显示的中文短标签（尽量控制在四个字以内）。
    pub label: &'static str,
    pub english: &'static str,
    pub file: &'static str,
    pub args: &'static str,
}

impl Item {
    pub fn power(&self) -> bool {
        matches!(self.key, "lock" | "sleep" | "restart" | "shutdown")
    }
}

/// 排布顺序就是网格顺序：四行五列，常用的放前面，电源类单独一行放最后。
pub const ITEMS: &[Item] = &[
    Item { key: "this_pc", label: "我的电脑", english: "This PC", file: "explorer.exe", args: "shell:MyComputerFolder" },
    Item { key: "explorer", label: "资源管理器", english: "Explorer", file: "explorer.exe", args: "" },
    Item { key: "cmd", label: "命令行", english: "Command", file: "cmd.exe", args: "" },
    Item { key: "notepad", label: "记事本", english: "Notepad", file: "notepad.exe", args: "" },
    Item { key: "calc", label: "计算器", english: "Calculator", file: "calc.exe", args: "" },
    Item { key: "mspaint", label: "画图", english: "Paint", file: "mspaint.exe", args: "" },
    Item { key: "snip", label: "截图", english: "Screenshot", file: "ms-screenclip:", args: "" },
    Item { key: "taskmgr", label: "任务管理器", english: "Task Manager", file: "taskmgr.exe", args: "" },
    Item { key: "settings", label: "系统设置", english: "Settings", file: "explorer.exe", args: "shell:ms-settings:" },
    Item { key: "control", label: "控制面板", english: "Control Panel", file: "control.exe", args: "" },
    Item { key: "diskmgmt", label: "磁盘管理", english: "Disks", file: "diskmgmt.msc", args: "" },
    Item { key: "devmgmt", label: "设备管理器", english: "Devices", file: "devmgmt.msc", args: "" },
    Item { key: "services", label: "系统服务", english: "Services", file: "services.msc", args: "" },
    Item { key: "ncpa", label: "网络连接", english: "Network", file: "control.exe", args: "ncpa.cpl" },
    Item { key: "regedit", label: "注册表", english: "Registry", file: "regedit.exe", args: "" },
    Item { key: "mstsc", label: "远程桌面", english: "Remote Desktop", file: "mstsc.exe", args: "" },
    Item { key: "lock", label: "锁定屏幕", english: "Lock", file: "rundll32.exe", args: "user32.dll,LockWorkStation" },
    Item { key: "sleep", label: "睡眠", english: "Sleep", file: "rundll32.exe", args: "powrprof.dll,SetSuspendState 0,1,0" },
    Item { key: "restart", label: "重启", english: "Restart", file: "shutdown.exe", args: "/r /t 0" },
    Item { key: "shutdown", label: "关机", english: "Shut down", file: "shutdown.exe", args: "/s /t 0" },
];

pub fn find(key: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|item| item.key == key)
}

pub fn label(item: &Item) -> &'static str {
    if crate::locale::is_english() { item.english } else { item.label }
}

/// 电源类动作的确认文案（标题，补充说明）。
pub fn confirm(key: &str) -> Option<(&'static str, &'static str)> {
    Some(match key {
        "lock" => (
            crate::tr!("锁定屏幕？", "Lock the screen?"),
            crate::tr!("锁屏后需要密码重新进入。", "You will need your password to get back in."),
        ),
        "sleep" => (
            crate::tr!("让电脑进入睡眠？", "Put the PC to sleep?"),
            crate::tr!("工作不会丢失，唤醒后继续。", "Nothing is lost; it resumes when woken."),
        ),
        "restart" => (
            crate::tr!("重新启动电脑？", "Restart the PC?"),
            crate::tr!("未保存的内容会丢失。", "Unsaved work will be lost."),
        ),
        "shutdown" => (
            crate::tr!("确定要关机？", "Shut down the PC?"),
            crate::tr!("未保存的内容会丢失，之后需按电源键开机。", "Unsaved work will be lost; you will need the power button to start again."),
        ),
        _ => return None,
    })
}

/// 执行一个动作。用户取消提权或系统拒绝时按「已取消」处理，不弹错误。
#[cfg(windows)]
pub fn launch(key: &str) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let Some(item) = find(key) else {
        return Err(crate::tr!("未知的系统功能", "Unknown system tool").to_string());
    };
    let wide = |text: &str| text.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let file = wide(item.file);
    let args = wide(item.args);
    let operation = wide("open");
    let code = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(operation.as_ptr()),
            PCWSTR(file.as_ptr()),
            if item.args.is_empty() { PCWSTR::null() } else { PCWSTR(args.as_ptr()) },
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    }
    .0 as isize;
    match code {
        code if code > 32 => Ok(()),
        // 5 = 拒绝访问（UAC 被取消），31 / 1223 = 用户取消。
        5 | 31 | 1223 => Ok(()),
        code => Err(crate::tr!("打不开这个功能（错误 {}）", "Could not open it (error {})"; code)),
    }
}

#[cfg(not(windows))]
pub fn launch(_key: &str) -> Result<(), String> {
    Err("系统功能仅支持 Windows".into())
}
