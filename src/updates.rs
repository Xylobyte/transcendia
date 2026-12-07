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
use semver::Version;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    prerelease: bool,
    draft: bool,
}

pub fn check_for_updates(callback: impl FnOnce(String)) {
    let current =
        Version::parse(env!("CARGO_PKG_VERSION")).expect("Failed to parse current version");

    let releases: Vec<GithubRelease> = reqwest::blocking::Client::new()
        .get("https://api.github.com/repos/Xylobyte/transcendia/releases?per_page=10")
        .header("User-Agent", "Transcendia")
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_or(Vec::new(), |r| r.json().unwrap_or_default());

    let latest = releases
        .into_iter()
        .find(|release| !release.draft)
        .and_then(|release| Version::parse(&release.tag_name.trim_start_matches('v')).ok());

    if let Some(new_version) = latest {
        if new_version > current {
            callback(new_version.to_string());
        }
    }
}
