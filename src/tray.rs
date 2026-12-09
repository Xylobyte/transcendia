/*
 * Copyright © 2025 Nantsa Montillet
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as published
 * by the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */
use crate::platform_specifics::{toggle_modifiers, tray_icon_image};
use std::fmt::Display;
use tray_icon::menu::accelerator::{Accelerator, Code};
use tray_icon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub const ID_CONFIG: &str = "config";
pub const ID_SHOW_OVERLAY: &str = "show_overlay";
pub const ID_OPEN_GITHUB: &str = "open_github";
pub const ID_QUIT: &str = "quit";
pub const ID_NEW_VERSION: &str = "new_version";

pub struct Tray {
    _icon: TrayIcon,
    config: MenuItem,
    show_overlay: CheckMenuItem,
    new_version: MenuItem,
}

fn load_icon() -> Option<Icon> {
    let img = tray_icon_image().ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

impl Tray {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let info = MenuItem::with_id(
            "info",
            format!("Transcendia - v{}", env!("CARGO_PKG_VERSION")),
            false,
            None,
        );
        let config_item = MenuItem::with_id(ID_CONFIG, "Configuration", true, None);
        let show_overlay = CheckMenuItem::with_id(
            ID_SHOW_OVERLAY,
            "Show overlay",
            true,
            true,
            Some(Accelerator::new(toggle_modifiers(), Code::KeyT)),
        );
        let new_version = MenuItem::with_id(ID_NEW_VERSION, "The app is up-to-date", false, None);
        let open_github = MenuItem::with_id(ID_OPEN_GITHUB, "View project on GitHub", true, None);
        let quit = MenuItem::with_id(ID_QUIT, "Quit Transcendia", true, None);

        let menu = Menu::new();
        menu.append_items(&[
            &info,
            &new_version,
            &PredefinedMenuItem::separator(),
            &config_item,
            &show_overlay,
            &PredefinedMenuItem::separator(),
            &open_github,
            &quit,
        ])?;

        let mut builder = TrayIconBuilder::new()
            .with_id("main")
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(true)
            .with_tooltip("Transcendia");
        if let Some(icon) = load_icon() {
            builder = builder.with_icon(icon);
        } else {
            log::warn!("Cannot decode tray icon");
        }
        let icon = builder.build()?;

        Ok(Self {
            _icon: icon,
            config: config_item,
            show_overlay,
            new_version,
        })
    }

    pub fn set_config_enabled(&self, enabled: bool) {
        self.config.set_enabled(enabled);
    }

    pub fn set_overlay_checked(&self, checked: bool) {
        self.show_overlay.set_checked(checked);
    }

    pub fn set_new_version(&self, version: impl Display) {
        self.new_version.set_enabled(true);
        self.new_version
            .set_text(&format!("New version available: {}", version));
    }
}
