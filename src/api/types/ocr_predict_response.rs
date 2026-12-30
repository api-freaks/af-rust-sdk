pub use crate::prelude::*;

/// The text read from the files sent.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OcrPredictResponse {
    /// One entry for each image, page, file or zone sent, in the order sent. By default each entry is a string, with line breaks as \n and tables as HTML. With new_line=1 each entry is an array of strings, one for each line. For a text CAPTCHA the string is the code.
    #[serde(rename = "OCRText")]
    #[serde(default)]
    pub ocr_text: Vec<OcrPredictResponseOcrTextItem>,
}

impl OcrPredictResponse {
    pub fn builder() -> OcrPredictResponseBuilder {
        <OcrPredictResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OcrPredictResponseBuilder {
    ocr_text: Option<Vec<OcrPredictResponseOcrTextItem>>,
}

impl OcrPredictResponseBuilder {
    pub fn ocr_text(mut self, value: Vec<OcrPredictResponseOcrTextItem>) -> Self {
        self.ocr_text = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OcrPredictResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ocr_text`](OcrPredictResponseBuilder::ocr_text)
    pub fn build(self) -> Result<OcrPredictResponse, BuildError> {
        Ok(OcrPredictResponse {
            ocr_text: self
                .ocr_text
                .ok_or_else(|| BuildError::missing_field("ocr_text"))?,
        })
    }
}
