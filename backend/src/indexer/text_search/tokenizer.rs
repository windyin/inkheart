use tantivy::tokenizer::{
    LowerCaser, RemoveLongFilter, TextAnalyzer, Token, TokenStream, Tokenizer,
};

pub const PDF_TEXT_TOKENIZER: &str = "pdf_text";

/// PDFium replaces a line-end hyphen with one of these characters when it extracts page text.
const LINE_BREAK_MARKERS: [char; 2] = ['\u{2}', '\u{FFFE}'];

fn is_marker(c: char) -> bool {
    LINE_BREAK_MARKERS.contains(&c)
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || is_marker(c)
}

pub fn pdf_text_analyzer() -> TextAnalyzer {
    TextAnalyzer::builder(PdfTextTokenizer::default())
        .filter(RemoveLongFilter::limit(40))
        .filter(LowerCaser)
        .build()
}

/// Splits text into alphanumeric words like tantivy's `SimpleTokenizer`, and indexes a word broken by a line-break marker both as its segments and as the joined word.
#[derive(Clone, Default)]
pub struct PdfTextTokenizer {
    tokens: Vec<Token>,
}

pub struct PdfTextTokenStream<'a> {
    tokens: &'a mut Vec<Token>,
    index: usize,
}

fn make_token(text: &str, offset_from: usize, offset_to: usize, position: usize) -> Token {
    Token {
        offset_from,
        offset_to,
        position,
        text: text.to_string(),
        position_length: 1,
    }
}

fn words(text: &str) -> Vec<(usize, &str)> {
    let mut words = Vec::new();
    let mut start: Option<usize> = None;

    for (offset, c) in text.char_indices() {
        match (is_word_char(c), start) {
            (true, None) => start = Some(offset),
            (false, Some(word_start)) => {
                words.push((word_start, &text[word_start..offset]));
                start = None;
            }
            _ => {}
        }
    }

    if let Some(word_start) = start {
        words.push((word_start, &text[word_start..]));
    }

    words
}

fn segments(word_offset: usize, word: &str) -> Vec<(usize, &str)> {
    let mut segments = Vec::new();
    let mut start = 0;

    for (offset, c) in word.char_indices() {
        if is_marker(c) {
            if offset > start {
                segments.push((word_offset + start, &word[start..offset]));
            }

            start = offset + c.len_utf8();
        }
    }

    if start < word.len() {
        segments.push((word_offset + start, &word[start..]));
    }

    segments
}

impl Tokenizer for PdfTextTokenizer {
    type TokenStream<'a> = PdfTextTokenStream<'a>;

    fn token_stream<'a>(&'a mut self, text: &'a str) -> PdfTextTokenStream<'a> {
        self.tokens.clear();
        let mut position = 0;

        for (word_offset, word) in words(text) {
            let word_end = word_offset + word.len();
            let segments = segments(word_offset, word);
            let last = segments.len().saturating_sub(1);

            if segments.len() > 1 {
                let joined: String = segments.iter().map(|(_, segment)| *segment).collect();

                for (k, (segment_offset, segment)) in segments.iter().enumerate() {
                    let segment_end = segment_offset + segment.len();
                    self.tokens.push(make_token(
                        segment,
                        *segment_offset,
                        segment_end,
                        position + k,
                    ));

                    if k == 0 || k == last {
                        self.tokens
                            .push(make_token(&joined, word_offset, word_end, position + k));
                    }
                }
            } else if let Some((segment_offset, segment)) = segments.first() {
                self.tokens.push(make_token(
                    segment,
                    *segment_offset,
                    segment_offset + segment.len(),
                    position,
                ));
            }

            position += segments.len();
        }

        PdfTextTokenStream {
            tokens: &mut self.tokens,
            index: 0,
        }
    }
}

impl TokenStream for PdfTextTokenStream<'_> {
    fn advance(&mut self) -> bool {
        if self.index < self.tokens.len() {
            self.index += 1;
            return true;
        }

        false
    }

    fn token(&self) -> &Token {
        &self.tokens[self.index - 1]
    }

    fn token_mut(&mut self) -> &mut Token {
        &mut self.tokens[self.index - 1]
    }
}

#[cfg(test)]
mod tests {
    use tantivy::tokenizer::SimpleTokenizer;

    use super::*;

    fn tokens(analyzer: &mut TextAnalyzer, text: &str) -> Vec<(String, usize)> {
        let mut stream = analyzer.token_stream(text);
        let mut tokens = Vec::new();

        while stream.advance() {
            let token = stream.token();
            tokens.push((token.text.clone(), token.position));
        }

        tokens
    }

    fn pdf_tokens(text: &str) -> Vec<(String, usize)> {
        tokens(&mut pdf_text_analyzer(), text)
    }

    fn expected(pairs: &[(&str, usize)]) -> Vec<(String, usize)> {
        pairs
            .iter()
            .map(|(text, position)| (text.to_string(), *position))
            .collect()
    }

    #[test]
    fn text_without_markers_matches_default_analyzer() {
        let mut default_analyzer = TextAnalyzer::builder(SimpleTokenizer::default())
            .filter(RemoveLongFilter::limit(40))
            .filter(LowerCaser)
            .build();

        let samples = [
            "The Keeper of Tomes appoints individuals",
            "half-orc fighters, 3d6 damage; AC 15 (natural armor)",
            "Ça va? Øresund, naïve café «déjà vu»",
            "  leading and trailing whitespace  ",
            "a supercalifragilisticexpialidociousandthensomemoreletters word",
            "",
        ];

        for sample in samples {
            assert_eq!(
                pdf_tokens(sample),
                tokens(&mut default_analyzer, sample),
                "sample: {sample:?}"
            );
        }
    }

    #[test]
    fn soft_hyphen_break_indexes_segments_and_joined_word() {
        assert_eq!(
            pdf_tokens("The in\u{2}formation age"),
            expected(&[
                ("the", 0),
                ("in", 1),
                ("information", 1),
                ("formation", 2),
                ("information", 2),
                ("age", 3),
            ])
        );
    }

    #[test]
    fn compound_break_indexes_segments_and_joined_word() {
        assert_eq!(
            pdf_tokens("a half\u{2}orc fighter"),
            expected(&[
                ("a", 0),
                ("half", 1),
                ("halforc", 1),
                ("orc", 2),
                ("halforc", 2),
                ("fighter", 3),
            ])
        );
    }

    #[test]
    fn fffe_marker_is_a_line_break_marker() {
        assert_eq!(
            pdf_tokens("in\u{FFFE}formation"),
            expected(&[
                ("in", 0),
                ("information", 0),
                ("formation", 1),
                ("information", 1)
            ])
        );
    }

    #[test]
    fn multiple_markers_in_one_word() {
        assert_eq!(
            pdf_tokens("anti\u{2}dis\u{2}establishment rises"),
            expected(&[
                ("anti", 0),
                ("antidisestablishment", 0),
                ("dis", 1),
                ("establishment", 2),
                ("antidisestablishment", 2),
                ("rises", 3),
            ])
        );
    }

    #[test]
    fn marker_at_word_edge_is_ignored() {
        assert_eq!(
            pdf_tokens("\u{2}word next\u{2}"),
            expected(&[("word", 0), ("next", 1)])
        );
    }

    #[test]
    fn lone_marker_produces_no_token() {
        assert_eq!(
            pdf_tokens("one \u{2} two"),
            expected(&[("one", 0), ("two", 1)])
        );
    }

    #[test]
    fn offsets_point_at_each_segment_and_the_whole_word() {
        let mut analyzer = pdf_text_analyzer();
        let text = "x half\u{2}orc";
        let mut stream = analyzer.token_stream(text);
        let mut offsets = Vec::new();

        while stream.advance() {
            let token = stream.token();
            offsets.push((token.text.clone(), token.offset_from, token.offset_to));
        }

        assert_eq!(
            offsets,
            vec![
                ("x".to_string(), 0, 1),
                ("half".to_string(), 2, 6),
                ("halforc".to_string(), 2, 10),
                ("orc".to_string(), 7, 10),
                ("halforc".to_string(), 2, 10),
            ]
        );
    }
}
