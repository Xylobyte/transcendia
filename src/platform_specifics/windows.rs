/*
 * Copyright © 2026 Nantsa Montillet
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
use egui_wgpu::wgpu::{Backends, Dx12SwapchainKind};
use egui_wgpu::{WgpuConfiguration, WgpuSetup};
use global_hotkey::hotkey::Modifiers;
use image::{DynamicImage, ImageResult};
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::window::{Icon, WindowAttributes};

fn load_icon() -> Option<Icon> {
    let img = tray_icon_image().ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

pub fn platform_specifics_window_attrs(attrs: WindowAttributes, _: bool) -> WindowAttributes {
    #[cfg(target_os = "windows")]
    {
        use winit::platform::windows::WindowAttributesExtWindows;

        attrs
            .with_skip_taskbar(true)
            .with_position(LogicalPosition { x: 10, y: 10 })
            .with_inner_size(LogicalSize {
                width: 0,
                height: 0,
            })
    }
    #[cfg(not(target_os = "windows"))]
    attrs
}

pub fn set_taskbar_icon(attrs: WindowAttributes) -> WindowAttributes {
    #[cfg(target_os = "windows")]
    {
        use winit::platform::windows::WindowAttributesExtWindows;

        attrs.with_taskbar_icon(load_icon())
    }
    #[cfg(not(target_os = "windows"))]
    attrs
}

pub fn toggle_modifiers() -> Modifiers {
    Modifiers::CONTROL | Modifiers::SHIFT
}

pub fn tray_icon_image() -> ImageResult<DynamicImage> {
    image::load_from_memory(include_bytes!("../../icons/128x128.png"))
}

pub fn wgpu_config() -> WgpuConfiguration {
    let mut config = WgpuConfiguration::default();

    if let WgpuSetup::CreateNew(ref mut setup) = config.wgpu_setup {
        setup.instance_descriptor.backends = Backends::DX12;

        setup
            .instance_descriptor
            .backend_options
            .dx12
            .presentation_system = Dx12SwapchainKind::DxgiFromVisual;
    }

    config
}
