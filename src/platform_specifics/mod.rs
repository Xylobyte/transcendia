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

pub mod macos;
pub mod windows;

#[cfg(target_os = "macos")]
pub use macos::platform_specifics_window_attrs;
#[cfg(target_os = "windows")]
pub use windows::platform_specifics_window_attrs;

#[cfg(target_os = "macos")]
pub use macos::toggle_modifiers;
#[cfg(target_os = "windows")]
pub use windows::toggle_modifiers;

#[cfg(target_os = "macos")]
pub use macos::tray_icon_image;
#[cfg(target_os = "windows")]
pub use windows::tray_icon_image;

#[cfg(target_os = "macos")]
pub use macos::wgpu_config;
#[cfg(target_os = "windows")]
pub use windows::wgpu_config;
