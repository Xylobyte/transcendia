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
use egui_wgpu::WgpuConfiguration;
use crate::events::UserEvent;
use global_hotkey::hotkey::Modifiers;
use image::{DynamicImage, ImageResult};
use log::error;
use winit::event_loop::EventLoopBuilder;
use winit::window::WindowAttributes;

/// Must be called on the main thread.
pub fn make_popup_window(window: &winit::window::Window) {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSPopUpMenuWindowLevel, NSView, NSWindowCollectionBehavior};
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};

        let Ok(handle) = window.window_handle() else {
            error!("No window handle");
            return;
        };
        let RawWindowHandle::AppKit(h) = handle.as_raw() else {
            error!("Not an AppKit window handle");
            return;
        };
        let view = h.ns_view.as_ptr() as *const NSView;
        if view.is_null() {
            error!("Invalid view pointer");
            return;
        }
        unsafe {
            let Some(ns_win) = (*view).window() else {
                error!("View has no window");
                return;
            };
            ns_win.setLevel(NSPopUpMenuWindowLevel);
            ns_win.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces);
        }
    }
}

pub fn request_screen_record_permissions() {
    #[cfg(target_os = "macos")]
    {
        use objc2_core_graphics::{CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};

        if !CGPreflightScreenCaptureAccess() {
            error!("No permission for screen capture !");
            CGRequestScreenCaptureAccess();
        }
    }
}

pub fn platform_specifics_window_attrs(attrs: WindowAttributes, first_mouse: bool) -> WindowAttributes {
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::WindowAttributesExtMacOS;

        attrs
            .with_has_shadow(false)
            .with_accepts_first_mouse(first_mouse)
    }
    #[cfg(not(target_os = "macos"))]
    attrs
}

pub fn with_activation_policy(event_loop: &mut EventLoopBuilder<UserEvent>) {
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};

        event_loop.with_activation_policy(ActivationPolicy::Accessory);
    }
}

pub fn toggle_modifiers() -> Modifiers {
    Modifiers::CONTROL | Modifiers::SHIFT
}

pub fn tray_icon_image() ->  ImageResult<DynamicImage> {
    image::load_from_memory(include_bytes!("../../icons/Logo_BW.png"))
}

pub fn wgpu_config() -> WgpuConfiguration {
    WgpuConfiguration::default()
}
