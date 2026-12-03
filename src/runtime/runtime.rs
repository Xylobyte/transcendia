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
use crate::config::SharedConfig;
use crate::monitors::TranscendiaMonitor;
use crate::platform_specifics::macos;
use crate::runtime::ocr::OcrResult;
use crate::runtime::ocr::TranscendiaOcr;
use crate::runtime::translations::TranscendiaTranslations;
use log::debug;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use xcap::Monitor;

pub struct TranscendiaRuntime {
    need_stop: Arc<AtomicBool>,
    is_running: Arc<AtomicBool>,
    config: SharedConfig,
}

impl TranscendiaRuntime {
    pub fn new(config: SharedConfig) -> Self {
        Self {
            need_stop: Arc::new(AtomicBool::new(false)),
            is_running: Arc::new(AtomicBool::new(false)),
            config,
        }
    }

    pub fn start<F>(&self, models_dir: PathBuf, sink: F)
    where
        F: Fn(Vec<OcrResult>) + Send + 'static,
    {
        debug!("Starting transcendia runtime");

        if self.is_running.load(Ordering::Acquire) {
            self.need_stop.store(false, Ordering::Release);
            if self.is_running.load(Ordering::Acquire) {
                return;
            }
        }
        self.is_running.store(true, Ordering::Release);

        let need_stop = self.need_stop.clone();
        let is_running = self.is_running.clone();
        let config = self.config.clone();

        std::thread::spawn(move || {
            macos::request_screen_record_permissions();

            let mut monitor_id = config.lock().unwrap().monitor;
            let mut monitor = Monitor::load(monitor_id);
            let mut ocr_engine = TranscendiaOcr::new(&models_dir);
            let mut translation_engine =
                TranscendiaTranslations::new(&models_dir, "eng_Latn", "fra_Latn");

            loop {
                if need_stop.load(Ordering::Relaxed) {
                    need_stop.store(false, Ordering::Release);
                    is_running.store(false, Ordering::Release);
                    break;
                }

                let config_lock = config.lock().unwrap();
                if config_lock.monitor != monitor_id {
                    monitor_id = config_lock.monitor;
                    monitor = Monitor::load(monitor_id);
                }
                let region = config_lock.region;
                let resolution_multiplier = config_lock.resolution_multiplier;
                debug!(
                    "source_lang: {}, target_lang: {}",
                    config_lock.source_lang, config_lock.target_lang
                );
                if translation_engine.source_lang != config_lock.source_lang
                    || translation_engine.target_lang != config_lock.target_lang
                {
                    translation_engine.source_lang = config_lock.source_lang.to_string();
                    translation_engine.target_lang = config_lock.target_lang.to_string();
                    translation_engine.clear_cache();
                }
                drop(config_lock);

                let mut time = Instant::now();

                let image = monitor.capture_and_crop(resolution_multiplier, &region);

                let capture_time = time.elapsed();
                time = Instant::now();

                let threshold_x = (image.width() / 400).max(1) as i32;
                let threshold_y = (image.height() / 400).max(1) as i32;
                let texts = ocr_engine.extract(
                    image,
                    resolution_multiplier,
                    threshold_x,
                    threshold_y,
                    &translation_engine.source_lang,
                );

                let extract_time = time.elapsed();
                time = Instant::now();

                let texts = translation_engine.translate(texts);

                let translate_time = time.elapsed();
                debug!(
                    "\nCapture time : {}ms\nExtract time : {}ms\nTranslate time : {}ms",
                    capture_time.as_millis(),
                    extract_time.as_millis(),
                    translate_time.as_millis()
                );

                sink(texts);
            }
        });
    }

    pub fn stop(&self) {
        debug!("Stopping transcendia runtime");
        self.need_stop.store(true, Ordering::Release);
    }
}
