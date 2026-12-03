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
use crate::models::CTRANSLATE_TOK;
use crate::runtime::ocr::OcrResult;
use ct2rs::{ComputeType, Config, TranslationOptions};
use ct2rs_sys::Translator;
use icu_segmenter::options::SentenceBreakInvariantOptions;
use icu_segmenter::{SentenceSegmenter, SentenceSegmenterBorrowed};
use log::debug;
use moka::sync::Cache;
use std::collections::HashMap;
use std::path::Path;
use tokenizers::Tokenizer;

pub struct TranscendiaTranslations {
    sentence_segmenter: SentenceSegmenterBorrowed<'static>,
    translations_history: Cache<String, String>,
    tokenizer: Tokenizer,
    translator: Translator,
    pub source_lang: String,
    pub target_lang: String,
}

impl TranscendiaTranslations {
    pub fn new<L: ToString>(models_dir: &Path, src_lang: L, target_lang: L) -> Self {
        let tok = models_dir.join(CTRANSLATE_TOK);
        let model = models_dir.to_path_buf();

        Self {
            sentence_segmenter: SentenceSegmenter::new(SentenceBreakInvariantOptions::default()),
            translations_history: Cache::builder()
                .weigher(|_, v: &String| v.len().try_into().unwrap_or(u32::MAX))
                .max_capacity(100 * 1024 * 1024) // Max 100MiB of cache
                .build(),
            tokenizer: Tokenizer::from_file(tok).unwrap(),
            translator: Translator::new(
                model,
                &Config {
                    compute_type: ComputeType::INT8,
                    num_threads_per_replica: 4,
                    ..Default::default()
                },
            )
            .unwrap(),
            source_lang: src_lang.to_string(),
            target_lang: target_lang.to_string(),
        }
    }

    pub fn translate(&mut self, mut texts: Vec<OcrResult>) -> Vec<OcrResult> {
        let texts_len = texts.len();

        if texts_len == 0 {
            return Vec::new();
        }

        // Source index -> (Translation result index, original separator)
        let mut corresponding_indices: HashMap<usize, Vec<(usize, String)>> = HashMap::new();

        let mut encodings = Vec::with_capacity(texts_len);

        // Split OCR results into sentences and encode them.
        for (i, text) in texts.iter_mut().enumerate() {
            if let Some(translated) = self.translations_history.get(text.text.as_str()) {
                text.text = translated;
                continue;
            }

            let boundaries: Vec<usize> = self
                .sentence_segmenter
                .segment_str(text.text.as_str())
                .collect();

            let mut indices = Vec::new();

            for w in boundaries.windows(2) {
                let segment = &text.text[w[0]..w[1]];

                let content_len = segment.trim_end_matches(char::is_whitespace).len();

                let (sentence, separator) = segment.split_at(content_len);

                if sentence.trim().is_empty() {
                    continue;
                }

                let Ok(encoding) = self.tokenizer.encode(sentence, false) else {
                    return Vec::new();
                };

                encodings.push(encoding);

                indices.push((encodings.len() - 1, separator.to_string()));
            }

            corresponding_indices.insert(i, indices);
        }

        // Build translation batch.
        let mut batch_tokens = Vec::with_capacity(encodings.len());

        for encoding in &encodings {
            let mut tokens = Vec::with_capacity(encoding.get_tokens().len() + 2);

            tokens.push(self.source_lang.as_str());
            tokens.extend(encoding.get_tokens().iter().map(String::as_str));
            tokens.push("</s>");

            batch_tokens.push(tokens);
        }

        let target_prefix = vec![vec![self.target_lang.as_str()]; encodings.len()];

        // Translate all sentences in a single batch.
        let results = if !batch_tokens.is_empty() {
            self.translator
                .translate_batch_with_target_prefix(
                    &batch_tokens,
                    &target_prefix,
                    &TranslationOptions {
                        beam_size: 1,
                        repetition_penalty: 1.1,
                        no_repeat_ngram_size: 3,
                        max_decoding_length: 128,
                        ..Default::default()
                    },
                    None,
                )
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        // Reconstruct original OCR results.
        for (i, text) in texts.iter_mut().enumerate() {
            let Some(indices) = corresponding_indices.get(&i) else {
                continue;
            };

            let mut string_b = String::new();

            for (index, separator) in indices {
                let Some(tokens) = results.get(*index).and_then(|t| t.output()) else {
                    continue;
                };

                let ids: Vec<u32> = tokens
                    .iter()
                    .filter(|t| *t != &self.target_lang)
                    .filter_map(|t| self.tokenizer.token_to_id(t))
                    .collect();

                match self.tokenizer.decode(&ids, true) {
                    Ok(decoded) => {
                        string_b.push_str(&decoded);
                        string_b.push_str(separator);
                    }
                    Err(e) => debug!("Decode error: {}", e),
                }
            }

            let string_b = string_b.trim_end();

            self.translations_history
                .insert(text.text.clone(), string_b.to_string());

            text.text = string_b.into();
        }

        texts
    }

    pub fn clear_cache(&mut self) {
        self.translations_history.invalidate_all();
    }
}
