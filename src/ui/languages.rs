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

pub const LANGUAGES: &[(&str, &str)] = &[
    ("eng_Latn", "English"),
    ("fra_Latn", "French"),
    ("spa_Latn", "Spanish"),
    ("deu_Latn", "German"),
    ("por_Latn", "Portuguese (Portugal)"),
    ("por_Latn", "Portuguese (Brazil)"),
    ("ita_Latn", "Italian"),
    ("nld_Latn", "Dutch"),
    ("swe_Latn", "Swedish"),
    ("dan_Latn", "Danish"),
    ("nob_Latn", "Norwegian Bokmål"),
    ("nno_Latn", "Norwegian Nynorsk"),
    ("fin_Latn", "Finnish"),
    ("pol_Latn", "Polish"),
    ("ces_Latn", "Czech"),
    ("hun_Latn", "Hungarian"),
    ("ron_Latn", "Romanian"),
    ("rus_Cyrl", "Russian"),
    ("tur_Latn", "Turkish"),
    ("ell_Grek", "Greek"),
    ("zho_Hans", "Chinese (Simplified)"),
    ("zho_Hant", "Chinese (Traditional)"),
    ("jpn_Jpan", "Japanese"),
    ("kor_Hang", "Korean"),
    ("slv_Latn", "Slovenian"),
    ("slk_Latn", "Slovak"),
    ("bul_Cyrl", "Bulgarian"),
    ("lit_Latn", "Lithuanian"),
    ("lvs_Latn", "Latvian"),
    ("vie_Latn", "Vietnamese"),
    ("tha_Thai", "Thai"),
    ("ind_Latn", "Indonesian"),
    ("zsm_Latn", "Malay"),
    ("heb_Hebr", "Hebrew"),
    ("arb_Arab", "Arabic"),
    ("pes_Arab", "Persian (Farsi)"),
    ("hin_Deva", "Hindi"),
];

pub fn label_for(value: &str) -> &str {
    LANGUAGES
        .iter()
        .find(|(v, _)| *v == value)
        .map(|(_, l)| *l)
        .unwrap_or(value)
}
