use cpui::{Color, Theme};

/// 构建经过对比度调优的浅色与深色主题。
///
/// 相比 CPUI 默认深色主题：
/// - 主色（蓝色）与危险色（红色）上的前景文字/图标统一改为纯白 `#FFFFFF`，消除黑字配蓝底发闷的问题；
/// - 拉开 `muted`（轨道/凹槽）与 `surface`（卡片/分段选中滑块）的明度差，让分段控制器选中态清晰可辨。
pub fn build_themes() -> (Theme, Theme) {
    let light = Theme {
        accent: Color::hex(0x2563EB),
        accent_hover: Color::hex(0x1D4ED8),
        accent_active: Color::hex(0x1E40AF),
        accent_foreground: Color::hex(0xFFFFFF),
        danger: Color::hex(0xDC2626),
        danger_hover: Color::hex(0xB91C1C),
        danger_active: Color::hex(0x991B1B),
        danger_foreground: Color::hex(0xFFFFFF),
        ..Theme::light()
    };

    let dark = Theme {
        background: Color::hex(0x111318),
        foreground: Color::hex(0xF4F5F7),
        // 卡片与分段选中滑块明显亮于凹槽轨道，提高层次感与选中态识别度
        surface: Color::hex(0x232734),
        muted: Color::hex(0x161922),
        muted_foreground: Color::hex(0xA1A8B8),
        border: Color::hex(0x32384A),
        border_strong: Color::hex(0x4B546B),
        accent: Color::hex(0x2563EB),
        accent_hover: Color::hex(0x3B82F6),
        accent_active: Color::hex(0x1D4ED8),
        accent_foreground: Color::hex(0xFFFFFF),
        secondary: Color::hex(0x2D3343),
        secondary_foreground: Color::hex(0xF4F5F7),
        danger: Color::hex(0xDC2626),
        danger_hover: Color::hex(0xEF4444),
        danger_active: Color::hex(0xB91C1C),
        danger_foreground: Color::hex(0xFFFFFF),
        success: Color::hex(0x22C55E),
        warning: Color::hex(0xF59E0B),
        ring: Color::hex(0x60A5FA).alpha(0.45),
        shadow: Color::hex(0x000000).alpha(0.42),
        selection: Color::hex(0x3B82F6).alpha(0.36),
        ..Theme::dark()
    };

    (light, dark)
}
