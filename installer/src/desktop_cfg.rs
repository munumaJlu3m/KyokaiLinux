use crate::i18n::UiLang;

pub fn xkb_layout_for(lang: UiLang) -> (&'static str, &'static str) {
    match lang {
        UiLang::Ru => ("us,ru", "grp:alt_shift_toggle"),
        _ => ("us", ""),
    }
}

pub fn locale_gen_for(lang: UiLang) -> &'static str {
    match lang {
        UiLang::Ru => "en_US.UTF-8 UTF-8\nru_RU.UTF-8 UTF-8\n",
        UiLang::Ja => "en_US.UTF-8 UTF-8\nja_JP.UTF-8 UTF-8\n",
        UiLang::Es => "en_US.UTF-8 UTF-8\nes_ES.UTF-8 UTF-8\n",
        UiLang::Zh => "en_US.UTF-8 UTF-8\nzh_CN.UTF-8 UTF-8\n",
        UiLang::En => "en_US.UTF-8 UTF-8\n",
    }
}

pub fn locale_conf_for(lang: UiLang) -> &'static str {
    match lang {
        UiLang::Ru => "LANG=ru_RU.UTF-8\nLC_MESSAGES=ru_RU.UTF-8\n",
        UiLang::Ja => "LANG=ja_JP.UTF-8\n",
        UiLang::Es => "LANG=es_ES.UTF-8\n",
        UiLang::Zh => "LANG=zh_CN.UTF-8\n",
        UiLang::En => "LANG=en_US.UTF-8\n",
    }
}

pub fn vconsole_conf_for(lang: UiLang) -> &'static str {
    match lang {
        UiLang::Ru => "KEYMAP=us\nFONT=latarcyrheb-sun16\n",
        _ => "KEYMAP=us\n",
    }
}

pub fn generate_labwc_rc(
    terminal: &str,
    file_manager: &str,
    launcher: Option<&str>,
) -> String {
    let launch_cmd = launcher.unwrap_or("fuzzel");
    let fm_bind = if file_manager.is_empty() {
        String::new()
    } else {
        format!(
            "    <keybind key=\"W-e\">\n      <action name=\"Execute\" command=\"{}\"/>\n    </keybind>\n",
            file_manager
        )
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<labwc_config>\n\
  <core>\n\
    <gap>4</gap>\n\
    <adaptiveSync>no</adaptiveSync>\n\
  </core>\n\
  <desktops>\n\
    <number>3</number>\n\
    <popupTime>0</popupTime>\n\
    <names>\n\
      <name>1</name>\n\
      <name>2</name>\n\
      <name>3</name>\n\
    </names>\n\
  </desktops>\n\
  <theme>\n\
    <cornerRadius>0</cornerRadius>\n\
    <font place=\"ActiveWindow\" name=\"DejaVu Sans\" size=\"10\" slant=\"normal\" weight=\"normal\"/>\n\
    <font place=\"InactiveWindow\" name=\"DejaVu Sans\" size=\"10\" slant=\"normal\" weight=\"normal\"/>\n\
    <font place=\"MenuItem\" name=\"DejaVu Sans\" size=\"10\" slant=\"normal\" weight=\"normal\"/>\n\
  </theme>\n\
  <keyboard>\n\
    <default/>\n\
    <repeatRate>35</repeatRate>\n\
    <repeatDelay>300</repeatDelay>\n\
    <keybind key=\"W-Return\">\n\
      <action name=\"Execute\" command=\"{term}\"/>\n\
    </keybind>\n\
    <keybind key=\"W-b\">\n\
      <action name=\"Execute\" command=\"/usr/local/bin/kyokai-browser\"/>\n\
    </keybind>\n\
    <keybind key=\"W-f\">\n\
      <action name=\"Execute\" command=\"{launch}\"/>\n\
    </keybind>\n\
{fm}\
    <keybind key=\"W-q\">\n\
      <action name=\"Close\"/>\n\
    </keybind>\n\
    <keybind key=\"A-F4\">\n\
      <action name=\"Close\"/>\n\
    </keybind>\n\
    <keybind key=\"W-m\">\n\
      <action name=\"ToggleMaximize\"/>\n\
    </keybind>\n\
    <keybind key=\"W-S-f\">\n\
      <action name=\"ToggleFullscreen\"/>\n\
    </keybind>\n\
    <keybind key=\"A-Tab\">\n\
      <action name=\"NextWindow\"/>\n\
    </keybind>\n\
    <keybind key=\"Print\">\n\
      <action name=\"Execute\" command=\"/usr/local/bin/kyokai-screenshot full\"/>\n\
    </keybind>\n\
    <keybind key=\"S-Print\">\n\
      <action name=\"Execute\" command=\"/usr/local/bin/kyokai-screenshot region\"/>\n\
    </keybind>\n\
    <keybind key=\"W-S-e\">\n\
      <action name=\"Exit\"/>\n\
    </keybind>\n\
    <keybind key=\"W-1\">\n\
      <action name=\"GoToDesktop\" to=\"1\"/>\n\
    </keybind>\n\
    <keybind key=\"W-2\">\n\
      <action name=\"GoToDesktop\" to=\"2\"/>\n\
    </keybind>\n\
    <keybind key=\"W-3\">\n\
      <action name=\"GoToDesktop\" to=\"3\"/>\n\
    </keybind>\n\
    <keybind key=\"W-S-1\">\n\
      <action name=\"SendToDesktop\" to=\"1\" follow=\"no\"/>\n\
    </keybind>\n\
    <keybind key=\"W-S-2\">\n\
      <action name=\"SendToDesktop\" to=\"2\" follow=\"no\"/>\n\
    </keybind>\n\
    <keybind key=\"W-S-3\">\n\
      <action name=\"SendToDesktop\" to=\"3\" follow=\"no\"/>\n\
    </keybind>\n\
  </keyboard>\n\
  <mouse>\n\
    <default/>\n\
    <context name=\"Root\">\n\
      <mousebind button=\"Right\" action=\"Press\">\n\
        <action name=\"ShowMenu\" menu=\"root-menu\"/>\n\
      </mousebind>\n\
    </context>\n\
  </mouse>\n\
</labwc_config>\n",
        term = terminal,
        launch = launch_cmd,
        fm = fm_bind
    )
}

pub fn generate_labwc_menu(terminal: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<labwc_menu>\n\
  <menu id=\"root-menu\" label=\"Kyokai\">\n\
    <item label=\"Terminal\">\n\
      <action name=\"Execute\" command=\"{term}\"/>\n\
    </item>\n\
    <separator/>\n\
    <item label=\"Reconfigure\">\n\
      <action name=\"Reconfigure\"/>\n\
    </item>\n\
    <item label=\"Exit\">\n\
      <action name=\"Exit\"/>\n\
    </item>\n\
  </menu>\n\
</labwc_menu>\n",
        term = terminal
    )
}

pub fn generate_labwc_environment(lang: UiLang, apply_dark_gtk: bool) -> String {
    let (layout, options) = xkb_layout_for(lang);
    let mut s = format!(
        "XKB_DEFAULT_LAYOUT={}\nXDG_CURRENT_DESKTOP=labwc:wlroots\n",
        layout
    );
    if !options.is_empty() {
        s.push_str(&format!("XKB_DEFAULT_OPTIONS={}\n", options));
    }
    if apply_dark_gtk {
        s.push_str("GTK_THEME=Adwaita:dark\n");
    }
    s
}

pub fn generate_labwc_autostart(has_polkit_gnome: bool, apply_dark_gtk: bool) -> String {
    let mut s = String::new();
    s.push_str("dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP >/dev/null 2>&1 &\n");
    if apply_dark_gtk {
        s.push_str("gsettings set org.gnome.desktop.interface color-scheme 'prefer-dark' >/dev/null 2>&1 &\n");
        s.push_str("gsettings set org.gnome.desktop.interface gtk-theme 'Adwaita-dark' >/dev/null 2>&1 &\n");
    }
    s.push_str("gnome-keyring-daemon --start --components=secrets >/dev/null 2>&1 &\n");
    if has_polkit_gnome {
        s.push_str("/usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1 >/dev/null 2>&1 &\n");
    }
    s.push_str("swaybg -c '#0e0e0e' >/dev/null 2>&1 &\n");
    s.push_str("mako >/dev/null 2>&1 &\n");
    s.push_str("waybar -c \"$HOME/.config/labwc/waybar.jsonc\" -s \"$HOME/.config/labwc/waybar.css\" >/dev/null 2>&1 &\n");
    s
}

pub fn generate_sway_config(
    terminal: &str,
    file_manager: &str,
    launcher: &str,
    has_polkit_gnome: bool,
    lang: UiLang,
) -> String {
    let (layout, options) = xkb_layout_for(lang);
    let mut s = String::new();
    s.push_str("include /etc/sway/config\n");
    s.push_str(&format!("input * {{\n    xkb_layout \"{}\"\n", layout));
    if !options.is_empty() {
        s.push_str(&format!("    xkb_options \"{}\"\n", options));
    }
    s.push_str("}\n");
    s.push_str("bindsym Print exec /usr/local/bin/kyokai-screenshot full\n");
    s.push_str("bindsym Shift+Print exec /usr/local/bin/kyokai-screenshot region\n");
    s.push_str(&format!("set $term {}\n", terminal));
    s.push_str(&format!("set $menu {}\n", launcher));
    s.push_str(&format!("bindsym Mod4+Return exec {}\n", terminal));
    s.push_str("bindsym Mod4+b exec /usr/local/bin/kyokai-browser\n");
    s.push_str(&format!("bindsym Mod4+f exec {}\n", launcher));
    if !file_manager.is_empty() {
        s.push_str(&format!("bindsym Mod4+e exec {}\n", file_manager));
    }
    s.push_str("exec_always dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP=sway\n");
    s.push_str("exec gnome-keyring-daemon --start --components=secrets\n");
    if has_polkit_gnome {
        s.push_str("exec /usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1\n");
    }
    s.push_str("exec mako\n");
    s
}

pub fn generate_niri_config(
    terminal: &str,
    file_manager: &str,
    launcher: &str,
    has_polkit_gnome: bool,
    lang: UiLang,
) -> String {
    let (layout, options) = xkb_layout_for(lang);
    let mut s = String::new();
    s.push_str("input {\n  keyboard {\n    xkb {\n");
    s.push_str(&format!("      layout \"{}\"\n", layout));
    if !options.is_empty() {
        s.push_str(&format!("      options \"{}\"\n", options));
    }
    s.push_str("    }\n  }\n}\n\n");
    s.push_str("spawn-at-startup \"gnome-keyring-daemon\" \"--start\" \"--components=secrets\"\n");
    if has_polkit_gnome {
        s.push_str("spawn-at-startup \"/usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1\"\n");
    }
    s.push_str("spawn-at-startup \"swaybg\" \"-c\" \"#0e0e0e\"\n");
    s.push_str("spawn-at-startup \"mako\"\n");
    s.push_str("spawn-at-startup \"waybar\"\n\n");
    s.push_str("binds {\n");
    s.push_str(&format!("  Mod+Return {{ spawn \"{}\"; }}\n", terminal));
    s.push_str("  Mod+B { spawn \"/usr/local/bin/kyokai-browser\"; }\n");
    s.push_str(&format!("  Mod+F {{ spawn \"{}\"; }}\n", launcher));
    if !file_manager.is_empty() {
        s.push_str(&format!("  Mod+E {{ spawn \"{}\"; }}\n", file_manager));
    }
    s.push_str("  Mod+Q { close-window; }\n");
    s.push_str("  Mod+Shift+E { quit; }\n");
    s.push_str("  Print { spawn \"/usr/local/bin/kyokai-screenshot\" \"full\"; }\n");
    s.push_str("  Shift+Print { spawn \"/usr/local/bin/kyokai-screenshot\" \"region\"; }\n");
    s.push_str("}\n");
    s
}

pub fn generate_i3_config(
    terminal: &str,
    file_manager: &str,
    launcher: &str,
    has_polkit_gnome: bool,
    lang: UiLang,
) -> String {
    let (layout, options) = xkb_layout_for(lang);
    let mut s = String::new();
    s.push_str("set $mod Mod4\n");
    s.push_str("font pango:DejaVu Sans Mono 10\n");
    s.push_str("exec --no-startup-id dbus-update-activation-environment --systemd DISPLAY XDG_CURRENT_DESKTOP=i3\n");
    s.push_str("exec --no-startup-id gnome-keyring-daemon --start --components=secrets\n");
    if has_polkit_gnome {
        s.push_str("exec --no-startup-id /usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1\n");
    }
    if !options.is_empty() {
        s.push_str(&format!(
            "exec_always --no-startup-id setxkbmap -layout {} -option {}\n",
            layout, options
        ));
    }
    s.push_str(&format!("bindsym $mod+Return exec {}\n", terminal));
    s.push_str("bindsym $mod+b exec /usr/local/bin/kyokai-browser\n");
    s.push_str(&format!("bindsym $mod+f exec {} -show drun\n", launcher));
    s.push_str(&format!("bindsym $mod+d exec {} -show drun\n", launcher));
    if !file_manager.is_empty() {
        s.push_str(&format!("bindsym $mod+e exec {}\n", file_manager));
    }
    s.push_str("bindsym $mod+q kill\n");
    s.push_str("bindsym $mod+Shift+e exit\n");
    s.push_str("bindsym Print exec /usr/local/bin/kyokai-screenshot full\n");
    s.push_str("bindsym Shift+Print exec /usr/local/bin/kyokai-screenshot region\n");
    s.push_str("for_window [class=\".*\"] border pixel 1\n");
    s.push_str("client.focused #e5e5e5 #161616 #ffffff #e5e5e5 #e5e5e5\n");
    s.push_str("client.unfocused #2a2a2a #0e0e0e #888888 #2a2a2a #2a2a2a\n");
    s.push_str("bar { status_command i3status }\n");
    s
}

pub fn generate_hyprland_lua(
    terminal: &str,
    file_manager: &str,
    launcher: &str,
    has_polkit_gnome: bool,
    apply_dark_gtk: bool,
    lang: UiLang,
) -> String {
    let (layout, options) = xkb_layout_for(lang);
    let mut s = String::new();
    s.push_str(&format!("local terminal = \"{}\"\n", terminal));
    s.push_str(&format!("local fileManager = \"{}\"\n", file_manager));
    s.push_str(&format!("local menu = \"{}\"\n", launcher));
    s.push_str("local mainMod = \"SUPER\"\n\n");
    s.push_str("hl.env(\"XCURSOR_SIZE\", \"24\")\n");
    s.push_str("hl.env(\"HYPRCURSOR_SIZE\", \"24\")\n");
    if apply_dark_gtk {
        s.push_str("hl.env(\"GTK_THEME\", \"Adwaita:dark\")\n");
    }
    s.push_str("hl.env(\"ELECTRON_OZONE_PLATFORM_HINT\", \"auto\")\n\n");
    s.push_str("hl.config({\n");
    s.push_str("  input = {\n");
    s.push_str(&format!("    kb_layout = \"{}\",\n", layout));
    if !options.is_empty() {
        s.push_str(&format!("    kb_options = \"{}\",\n", options));
    }
    s.push_str("    follow_mouse = 1,\n");
    s.push_str("  },\n");
    s.push_str("  general = {\n");
    s.push_str("    gaps_in = 4,\n");
    s.push_str("    gaps_out = 8,\n");
    s.push_str("    border_size = 1,\n");
    s.push_str("    col = {\n");
    s.push_str("      active_border = \"rgba(e5e5e5ee)\",\n");
    s.push_str("      inactive_border = \"rgba(2a2a2a88)\",\n");
    s.push_str("    },\n");
    s.push_str("  },\n");
    s.push_str("  decoration = {\n");
    s.push_str("    rounding = 0,\n");
    s.push_str("  },\n");
    s.push_str("})\n\n");
    s.push_str("hl.on(\"hyprland.start\", function ()\n");
    s.push_str("  hl.exec_cmd(\"dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP=Hyprland\")\n");
    if apply_dark_gtk {
        s.push_str("  hl.exec_cmd(\"gsettings set org.gnome.desktop.interface color-scheme 'prefer-dark'\")\n");
        s.push_str("  hl.exec_cmd(\"gsettings set org.gnome.desktop.interface gtk-theme 'Adwaita-dark'\")\n");
    }
    s.push_str("  hl.exec_cmd(\"gnome-keyring-daemon --start --components=secrets\")\n");
    if has_polkit_gnome {
        s.push_str("  hl.exec_cmd(\"/usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1\")\n");
    }
    s.push_str("  hl.exec_cmd(\"swaybg -c '#0e0e0e'\")\n");
    s.push_str("  hl.exec_cmd(\"mako\")\n");
    s.push_str("  hl.exec_cmd(\"sh -c 'waybar -c \\\"$HOME/.config/hypr/waybar.jsonc\\\" -s \\\"$HOME/.config/hypr/waybar.css\\\"'\")\n");
    s.push_str("end)\n\n");
    s.push_str("hl.bind(mainMod .. \" + Return\", hl.dsp.exec_cmd(terminal))\n");
    s.push_str("hl.bind(mainMod .. \" + B\", hl.dsp.exec_cmd(\"/usr/local/bin/kyokai-browser\"))\n");
    s.push_str("hl.bind(mainMod .. \" + F\", hl.dsp.exec_cmd(menu))\n");
    if !file_manager.is_empty() {
        s.push_str("hl.bind(mainMod .. \" + E\", hl.dsp.exec_cmd(fileManager))\n");
    }
    s.push_str("hl.bind(mainMod .. \" + Q\", hl.dsp.window.close())\n");
    s.push_str("hl.bind(mainMod .. \" + V\", hl.dsp.window.float({ action = \"toggle\" }))\n");
    s.push_str("hl.bind(mainMod .. \" + M\", hl.dsp.window.fullscreen({ mode = \"maximized\", action = \"toggle\" }))\n");
    s.push_str("hl.bind(mainMod .. \" + SHIFT + F\", hl.dsp.window.fullscreen({ mode = \"fullscreen\", action = \"toggle\" }))\n");
    s.push_str("hl.bind(mainMod .. \" + SHIFT + E\", hl.dsp.exec_cmd(\"hyprctl dispatch 'hl.dsp.exit()'\"))\n");
    s.push_str("hl.bind(mainMod .. \" + left\", hl.dsp.focus({ direction = \"left\" }))\n");
    s.push_str("hl.bind(mainMod .. \" + right\", hl.dsp.focus({ direction = \"right\" }))\n");
    s.push_str("hl.bind(mainMod .. \" + up\", hl.dsp.focus({ direction = \"up\" }))\n");
    s.push_str("hl.bind(mainMod .. \" + down\", hl.dsp.focus({ direction = \"down\" }))\n");
    s.push_str("for i = 1, 9 do\n");
    s.push_str("  local key = tostring(i)\n");
    s.push_str("  hl.bind(mainMod .. \" + \" .. key, hl.dsp.focus({ workspace = i }))\n");
    s.push_str("  hl.bind(mainMod .. \" + SHIFT + \" .. key, hl.dsp.window.move({ workspace = i }))\n");
    s.push_str("end\n");
    s.push_str("hl.bind(\"Print\", hl.dsp.exec_cmd(\"/usr/local/bin/kyokai-screenshot full\"))\n");
    s.push_str("hl.bind(\"SHIFT + Print\", hl.dsp.exec_cmd(\"/usr/local/bin/kyokai-screenshot region\"))\n");
    s
}

pub fn generate_browser_launcher_script() -> &'static str {
    "#!/bin/sh\n\
for b in chromium firefox librewolf brave google-chrome-stable zen-browser vivaldi-stable opera; do\n\
    if command -v \"$b\" >/dev/null 2>&1; then\n\
        exec \"$b\" \"$@\"\n\
    fi\n\
done\n\
if command -v notify-send >/dev/null 2>&1; then\n\
    notify-send -t 3000 \"KyokaiLinux\" \"No browser installed (e.g. sudo pacman -S chromium)\"\n\
fi\n\
exit 1\n"
}

pub fn generate_gtk_settings() -> &'static str {
    "[Settings]\ngtk-theme-name=Adwaita-dark\ngtk-application-prefer-dark-theme=1\ngtk-font-name=DejaVu Sans 10\n"
}

pub fn generate_gtk_css() -> &'static str {
    "window, dialog, .background { background-color: #0f0f0f; color: #e5e5e5; }\n\
headerbar, menubar, toolbar, .toolbar, .titlebar { background-color: #141414; color: #e5e5e5; border-color: #242424; box-shadow: none; }\n\
treeview, iconview, .view, textview text, list, listbox, row { background-color: #0c0c0c; color: #e5e5e5; }\n\
.sidebar, scrolledwindow, frame, paned > separator { background-color: #111111; color: #d4d4d4; border-color: #222222; }\n\
entry { background-color: #171717; color: #f0f0f0; border: 1px solid #303030; box-shadow: none; }\n\
button { background-color: #181818; color: #e5e5e5; border: 1px solid #2b2b2b; box-shadow: none; }\n\
button:hover { background-color: #232323; border-color: #444444; }\n\
*:selected, treeview:selected, iconview:selected, row:selected, menuitem:hover { background-color: #e5e5e5; color: #0a0a0a; }\n\
menu, .menu, popover { background-color: #121212; color: #e5e5e5; border: 1px solid #2e2e2e; }\n\
statusbar, .statusbar { background-color: #101010; color: #9a9a9a; border-top: 1px solid #222222; }\n\
scrollbar slider { background-color: #3a3a3a; }\n\
scrollbar slider:hover { background-color: #5a5a5a; }\n"
}

pub fn generate_mako_config() -> &'static str {
    "font=DejaVu Sans 10\n\
background-color=#121212\n\
text-color=#e5e5e5\n\
border-color=#333333\n\
border-size=1\n\
border-radius=0\n\
padding=10\n\
default-timeout=4000\n"
}

pub fn generate_labwc_waybar_jsonc(launcher: &str) -> String {
    format!(
        "{{\n  \"layer\": \"top\",\n  \"position\": \"top\",\n  \"height\": 28,\n  \"modules-left\": [\"custom/apps\", \"ext/workspaces\"],\n  \"modules-center\": [\"clock\"],\n  \"modules-right\": [\"cpu\", \"memory\", \"tray\"],\n  \"custom/apps\": {{\n    \"format\": \"Apps\",\n    \"on-click\": \"{}\",\n    \"tooltip\": false\n  }},\n  \"ext/workspaces\": {{\n    \"format\": \"{{name}}\",\n    \"sort-by-number\": true,\n    \"on-click\": \"activate\"\n  }},\n  \"clock\": {{\n    \"format\": \"{{:%H:%M  %Y-%m-%d}}\"\n  }},\n  \"cpu\": {{\n    \"interval\": 2,\n    \"format\": \"CPU: {{usage}}%\"\n  }},\n  \"memory\": {{\n    \"interval\": 2,\n    \"format\": \"RAM: {{used:0.1f}}/{{total:0.1f}}G ({{percentage}}%)\"\n  }},\n  \"tray\": {{\n    \"spacing\": 8\n  }}\n}}\n",
        launcher
    )
}

pub fn generate_hypr_waybar_jsonc() -> &'static str {
    "{\n  \"layer\": \"top\",\n  \"position\": \"top\",\n  \"height\": 28,\n  \"modules-left\": [\"custom/apps\", \"hyprland/workspaces\"],\n  \"modules-center\": [\"clock\"],\n  \"modules-right\": [\"cpu\", \"memory\", \"tray\"],\n  \"custom/apps\": {\n    \"format\": \"Apps\",\n    \"on-click\": \"fuzzel\",\n    \"tooltip\": false\n  },\n  \"hyprland/workspaces\": {\n    \"format\": \"{name}\",\n    \"on-click\": \"activate\",\n    \"persistent-workspaces\": {\n      \"*\": 3\n    }\n  },\n  \"clock\": {\n    \"format\": \"{:%H:%M  %Y-%m-%d}\"\n  },\n  \"cpu\": {\n    \"interval\": 2,\n    \"format\": \"CPU: {usage}%\"\n  },\n  \"memory\": {\n    \"interval\": 2,\n    \"format\": \"RAM: {used:0.1f}/{total:0.1f}G ({percentage}%)\"\n  },\n  \"tray\": {\n    \"spacing\": 8\n  }\n}\n"
}

pub fn generate_waybar_css() -> &'static str {
    "* { border: none; border-radius: 0; font-family: 'DejaVu Sans Mono', monospace; font-size: 12px; box-shadow: none; }\n\
window#waybar { background: #0c0c0c; color: #e5e5e5; border-bottom: 1px solid #242424; }\n\
#custom-apps { padding: 0 12px; margin-right: 6px; color: #e5e5e5; background: #161616; border-right: 1px solid #242424; }\n\
#custom-apps:hover { background: #242424; color: #ffffff; }\n\
#workspaces button { padding: 0 10px; color: #7e7e7e; background: transparent; border-right: 1px solid #1b1b1b; }\n\
#workspaces button.active { color: #ffffff; background: #1d1d1d; }\n\
#workspaces button:hover { color: #ffffff; background: #171717; }\n\
#clock, #cpu, #memory, #tray { padding: 0 10px; color: #dcdcdc; }\n"
}

pub fn generate_labwc_themerc() -> &'static str {
    "border.width: 1\n\
window.active.title.bg: Solid\n\
window.active.title.bg.color: #161616\n\
window.active.label.text.color: #f0f0f0\n\
window.active.border.color: #555555\n\
window.active.button.unpressed.image.color: #dcdcdc\n\
window.inactive.title.bg: Solid\n\
window.inactive.title.bg.color: #0e0e0e\n\
window.inactive.label.text.color: #888888\n\
window.inactive.border.color: #2a2a2a\n\
window.inactive.button.unpressed.image.color: #666666\n\
menu.border.width: 1\n\
menu.border.color: #3a3a3a\n\
menu.items.bg: Solid\n\
menu.items.bg.color: #121212\n\
menu.items.text.color: #e5e5e5\n\
menu.items.active.bg: Solid\n\
menu.items.active.bg.color: #e5e5e5\n\
menu.items.active.text.color: #0a0a0a\n\
menu.separator.color: #2c2c2c\n"
}

pub fn generate_fuzzel_config() -> &'static str {
    "[main]\n\
font=DejaVu Sans Mono:size=11\n\
prompt=\"> \"\n\
lines=12\n\
width=42\n\
horizontal-pad=16\n\
vertical-pad=12\n\
inner-pad=8\n\
\n\
[colors]\n\
background=101010f2\n\
text=e5e5e5ff\n\
prompt=999999ff\n\
input=ffffffff\n\
match=ffffffff\n\
selection=e5e5e5ff\n\
selection-text=0a0a0aff\n\
selection-match=000000ff\n\
border=3a3a3aff\n\
\n\
[border]\n\
width=1\n\
radius=0\n"
}

pub fn generate_browser_flags() -> &'static str {
    "--password-store=gnome-libsecret\n--ozone-platform-hint=auto\n"
}
