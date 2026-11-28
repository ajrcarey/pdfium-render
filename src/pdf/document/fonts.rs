//! Defines the [PdfFonts] struct, a collection of all the `PdfFont` objects in a
//! `PdfDocument`.

use crate::bindgen::{FPDF_DOCUMENT, FPDF_FONT, FPDF_FONT_TRUETYPE, FPDF_FONT_TYPE1};
use crate::error::{PdfiumError, PdfiumInternalError};
use crate::pdf::font::PdfFont;
use crate::pdfium::PdfiumLibraryBindingsAccessor;
use std::collections::HashMap;
use std::io::Read;
use std::marker::PhantomData;
use std::os::raw::{c_int, c_uint};

#[cfg(not(target_arch = "wasm32"))]
use std::fs::File;

#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::JsFuture;

#[cfg(target_arch = "wasm32")]
use js_sys::{ArrayBuffer, Uint8Array};

#[cfg(target_arch = "wasm32")]
use web_sys::{window, Blob, Response};

// The following dummy declaration is used only when running cargo doc.
// It allows documentation of WASM-specific functionality to be included
// in documentation generated on non-WASM targets.

#[cfg(doc)]
struct Blob;

#[cfg(doc)]
use {
    crate::pdf::document::page::object::text::PdfPageTextObject, crate::pdf::document::PdfDocument,
};

/// The 14 built-in fonts provided as part of the PDF specification.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum PdfFontBuiltin {
    TimesRoman,
    TimesBold,
    TimesItalic,
    TimesBoldItalic,
    Helvetica,
    HelveticaBold,
    HelveticaOblique,
    HelveticaBoldOblique,
    Courier,
    CourierBold,
    CourierOblique,
    CourierBoldOblique,
    Symbol,
    ZapfDingbats,
}

impl PdfFontBuiltin {
    /// Returns the PostScript name of this built-in PDF font, as listed on page 416
    /// of the PDF 1.7 specification.
    pub fn to_pdf_font_name(&self) -> &str {
        match self {
            PdfFontBuiltin::TimesRoman => "Times-Roman",
            PdfFontBuiltin::TimesBold => "Times-Bold",
            PdfFontBuiltin::TimesItalic => "Times-Italic",
            PdfFontBuiltin::TimesBoldItalic => "Times-BoldItalic",
            PdfFontBuiltin::Helvetica => "Helvetica",
            PdfFontBuiltin::HelveticaBold => "Helvetica-Bold",
            PdfFontBuiltin::HelveticaOblique => "Helvetica-Oblique",
            PdfFontBuiltin::HelveticaBoldOblique => "Helvetica-BoldOblique",
            PdfFontBuiltin::Courier => "Courier",
            PdfFontBuiltin::CourierBold => "Courier-Bold",
            PdfFontBuiltin::CourierOblique => "Courier-Oblique",
            PdfFontBuiltin::CourierBoldOblique => "Courier-BoldOblique",
            PdfFontBuiltin::Symbol => "Symbol",
            PdfFontBuiltin::ZapfDingbats => "ZapfDingbats",
        }
    }
}

/// A reusable token referencing a [PdfFont] previously added to the [PdfFonts] collection
/// of a `PdfDocument`.
#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq)]
pub struct PdfFontToken(FPDF_FONT);

impl PdfFontToken {
    #[inline]
    pub(crate) fn from_pdfium(handle: FPDF_FONT) -> Self {
        Self(handle)
    }

    #[inline]
    pub(crate) fn from_font(font: &PdfFont) -> Self {
        Self::from_pdfium(font.handle())
    }

    #[inline]
    pub(crate) fn handle(&self) -> FPDF_FONT {
        self.0
    }
}

/// Allows font-handling functions to take either a [PdfFont] owned instance, a [PdfFont] reference,
/// or a [PdfFontToken].
pub trait ToPdfFontToken {
    fn token(&self) -> PdfFontToken;
}

impl ToPdfFontToken for PdfFontToken {
    #[inline]
    fn token(&self) -> PdfFontToken {
        *self
    }
}

impl<'a> ToPdfFontToken for PdfFont<'a> {
    #[inline]
    fn token(&self) -> PdfFontToken {
        PdfFontToken::from_font(self)
    }
}

impl<'a> ToPdfFontToken for &'a PdfFont<'a> {
    #[inline]
    fn token(&self) -> PdfFontToken {
        PdfFontToken::from_font(self)
    }
}

/// A collection of all the [PdfFont] objects in a [PdfDocument].
pub struct PdfFonts<'a> {
    document_handle: FPDF_DOCUMENT,
    fonts: HashMap<PdfFontToken, PdfFont<'a>>,
    lifetime: PhantomData<&'a FPDF_DOCUMENT>,
}

impl<'a> PdfFonts<'a> {
    #[inline]
    pub(crate) fn from_pdfium(document_handle: FPDF_DOCUMENT) -> Self {
        PdfFonts {
            document_handle,
            fonts: HashMap::new(),
            lifetime: PhantomData,
        }
    }

    /// Returns a reusable [PdfFontToken] for the given built-in font.
    #[inline]
    pub fn new_built_in(&mut self, font: PdfFontBuiltin) -> PdfFontToken {
        let font = PdfFont::from_pdfium(
            unsafe {
                self.bindings()
                    .FPDFText_LoadStandardFont(self.document_handle, font.to_pdf_font_name())
            },
            Some(font),
            true,
        );

        let token = PdfFontToken(font.handle());

        self.fonts.insert(token, font);

        token
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Times-Roman" font.
    #[inline]
    pub fn times_roman(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::TimesRoman)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Times-Bold" font.
    #[inline]
    pub fn times_bold(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::TimesBold)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Times-Italic" font.
    #[inline]
    pub fn times_italic(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::TimesItalic)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Times-BoldItalic" font.
    #[inline]
    pub fn times_bold_italic(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::TimesBoldItalic)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Helvetica" font.
    #[inline]
    pub fn helvetica(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::Helvetica)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Helvetica-Bold" font.
    #[inline]
    pub fn helvetica_bold(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::HelveticaBold)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Helvetica-Oblique" font.
    #[inline]
    pub fn helvetica_oblique(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::HelveticaOblique)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Helvetica-BoldOblique" font.
    #[inline]
    pub fn helvetica_bold_oblique(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::HelveticaBoldOblique)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Courier" font.
    #[inline]
    pub fn courier(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::Courier)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Courier-Bold" font.
    #[inline]
    pub fn courier_bold(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::CourierBold)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Courier-Oblique" font.
    #[inline]
    pub fn courier_oblique(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::CourierOblique)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Courier-BoldOblique" font.
    #[inline]
    pub fn courier_bold_oblique(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::CourierBoldOblique)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "Symbol" font.
    #[inline]
    pub fn symbol(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::Symbol)
    }

    /// Returns a reusable [PdfFontToken] for the built-in "ZapfDingbats" font.
    #[inline]
    pub fn zapf_dingbats(&mut self) -> PdfFontToken {
        self.new_built_in(PdfFontBuiltin::ZapfDingbats)
    }

    /// Attempts to load a Type 1 font file from the given file path, returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// Set the `is_cid_font` parameter to `true` if the given font is keyed by a
    /// 16-bit character ID (CID), indicating that it supports an extended glyphset of
    /// 65,535 glyphs. This is typically the case with fonts that support Asian character sets
    /// or right-to-left languages.
    ///
    /// This function is not available when compiling to WASM. You have several options for
    /// loading font data in WASM:
    /// * Use the [PdfFonts::load_type1_from_fetch()] function to download font data from a
    ///   URL using the browser's built-in `fetch()` API. This function is only available when
    ///   compiling to WASM.
    /// * Use the [PdfFonts::load_type1_from_blob()] function to load font data from a
    ///   Javascript File or Blob object (such as a File object returned from an HTML
    ///   `<input type="file">` element). This function is only available when compiling to WASM.
    /// * Use the [PdfFonts::load_type1_from_reader()] function to load font data from any
    ///   valid Rust reader.
    /// * Use another method to retrieve the bytes of the target font over the network,
    ///   then load those bytes into Pdfium using the [PdfFonts::load_type1_from_bytes()] function.
    /// * Embed the bytes of the desired font directly into the compiled WASM module
    ///   using the `include_bytes!()` macro.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_type1_from_file(
        &mut self,
        path: &(impl AsRef<Path> + ?Sized),
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        self.load_type1_from_reader(File::open(path).map_err(PdfiumError::IoError)?, is_cid_font)
    }

    /// Attempts to load a Type 1 font file from the given reader, returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// Set the `is_cid_font` parameter to `true` if the given font is keyed by a
    /// 16-bit character ID (CID), indicating that it supports an extended glyphset of
    /// 65,535 glyphs. This is typically the case with fonts that support Asian character sets
    /// or right-to-left languages.
    pub fn load_type1_from_reader(
        &mut self,
        mut reader: impl Read,
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        let mut bytes = Vec::new();

        reader
            .read_to_end(&mut bytes)
            .map_err(PdfiumError::IoError)?;

        self.load_type1_from_bytes(bytes.as_slice(), is_cid_font)
    }

    /// Attempts to load a Type 1 font file from the given URL, returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// The Javascript `fetch()` API is used to download data over the network.
    ///
    /// Set the `is_cid_font` parameter to `true` if the given font is keyed by a
    /// 16-bit character ID (CID), indicating that it supports an extended glyphset of
    /// 65,535 glyphs. This is typically the case with fonts that support Asian character sets
    /// or right-to-left languages.
    ///
    /// This function is only available when compiling to WASM.
    #[cfg(any(doc, target_arch = "wasm32"))]
    pub async fn load_type1_from_fetch(
        &mut self,
        url: impl ToString,
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        if let Some(window) = window() {
            let fetch_result = JsFuture::from(window.fetch_with_str(url.to_string().as_str()))
                .await
                .map_err(PdfiumError::WebSysFetchError)?;

            debug_assert!(fetch_result.is_instance_of::<Response>());

            let response: Response = fetch_result
                .dyn_into()
                .map_err(|_| PdfiumError::WebSysInvalidResponseError)?;

            let blob: Blob =
                JsFuture::from(response.blob().map_err(PdfiumError::WebSysFetchError)?)
                    .await
                    .map_err(PdfiumError::WebSysFetchError)?
                    .into();

            self.load_type1_from_blob(blob, is_cid_font).await
        } else {
            Err(PdfiumError::WebSysWindowObjectNotAvailable)
        }
    }

    /// Attempts to load a Type 1 font from the given Blob, returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// A File object returned from a FileList is a suitable Blob:
    ///
    /// ```text
    /// <input id="filePicker" type="file">
    ///
    /// const file = document.getElementById('filePicker').files[0];
    /// ```
    ///
    /// Set the `is_cid_font` parameter to `true` if the given font is keyed by a
    /// 16-bit character ID (CID), indicating that it supports an extended glyphset of
    /// 65,535 glyphs. This is typically the case with fonts that support Asian character sets
    /// or right-to-left languages.
    ///
    /// This function is only available when compiling to WASM.
    #[cfg(any(doc, target_arch = "wasm32"))]
    pub async fn load_type1_from_blob(
        &mut self,
        blob: Blob,
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        let array_buffer: ArrayBuffer = JsFuture::from(blob.array_buffer())
            .await
            .map_err(PdfiumError::WebSysFetchError)?
            .into();

        let u8_array: Uint8Array = Uint8Array::new(&array_buffer);

        let bytes: Vec<u8> = u8_array.to_vec();

        self.load_type1_from_bytes(bytes.as_slice(), is_cid_font)
    }

    /// Attempts to load the given byte data as a Type 1 font file, returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// Set the `is_cid_font` parameter to `true` if the given font is keyed by a
    /// 16-bit character ID (CID), indicating that it supports an extended glyphset of
    /// 65,535 glyphs. This is typically the case with fonts that support Asian character sets
    /// or right-to-left languages.
    pub fn load_type1_from_bytes(
        &mut self,
        font_data: &[u8],
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        self.new_font_from_bytes(font_data, FPDF_FONT_TYPE1, is_cid_font)
    }

    #[cfg(any(
        feature = "pdfium_future",
        feature = "pdfium_8179",
        feature = "pdfium_8125",
        feature = "pdfium_7881",
        feature = "pdfium_7763",
        feature = "pdfium_7543",
        feature = "pdfium_7350",
        feature = "pdfium_7215",
        feature = "pdfium_7123",
        feature = "pdfium_6996",
        feature = "pdfium_6721",
        feature = "pdfium_6666",
        feature = "pdfium_6611",
        feature = "pdfium_6569",
        feature = "pdfium_6555",
        feature = "pdfium_6490",
        feature = "pdfium_6406",
        feature = "pdfium_6337",
        feature = "pdfium_6295",
    ))]
    #[cfg(not(target_arch = "wasm32"))]
    /// Attempts to load a Type 2 font file from the given reader whose glyphs are
    /// addressed by caller-chosen 16-bit character IDs (CIDs), returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// The font is embedded as a `Type0` font with a `CIDFontType2` descendant and
    /// `Identity-H` encoding. Unlike [PdfFonts::load_true_type_from_bytes], Pdfium does not
    /// derive the font's mappings from the font program; the caller supplies them:
    ///
    /// * `to_unicode_cmap` is the `ToUnicode` CMap program that maps each CID to the
    ///   Unicode text it represents. Text extraction, search, and copy-and-paste in
    ///   PDF viewers read this mapping.
    /// * `cid_to_gid_map` is the `CIDToGIDMap` stream data: one big-endian 16-bit glyph
    ///   index per CID, starting at CID 0.
    ///
    /// This allows text shaped outside Pdfium to be written as real text. Shaping can map
    /// several characters to one glyph (ligatures) or select glyphs a character map cannot
    /// reach (contextual forms in complex scripts). Neither can be expressed by
    /// [PdfPageTextObject::set_text], which looks each character up in the font's own
    /// character map. Write the CIDs into a text object with [PdfPageTextObject::set_charcodes].
    ///
    /// This function is not available when compiling to WASM. You have several options for
    /// loading font data in WASM:
    /// * Use the [PdfFonts::load_cid_type2_from_fetch()] function to download font data from a
    ///   URL using the browser's built-in `fetch()` API. This function is only available when
    ///   compiling to WASM.
    /// * Use the [PdfFonts::load_cid_type2_from_blob()] function to load font data from a
    ///   Javascript `File` or `Blob` object (such as a `File` object returned from an HTML
    ///   `<input type="file">` element). This function is only available when compiling to WASM.
    /// * Use the [PdfFonts::load_cid_type2_from_reader()] function to load font data from any
    ///   valid Rust reader.
    /// * Use another method to retrieve the bytes of the target font over the network,
    ///   then load those bytes into Pdfium using the [PdfFonts::load_cid_type2_from_bytes()] function.
    /// * Embed the bytes of the desired font directly into the compiled WASM module
    ///   using the `include_bytes!()` macro.
    pub fn load_cid_type2_from_file(
        &mut self,
        path: &(impl AsRef<Path> + ?Sized),
        to_unicode_cmap: &str,
        cid_to_gid_map: &[u8],
    ) -> Result<PdfFontToken, PdfiumError> {
        self.load_cid_type2_from_reader(
            File::open(path).map_err(PdfiumError::IoError)?,
            to_unicode_cmap,
            cid_to_gid_map,
        )
    }

    #[cfg(any(
        feature = "pdfium_future",
        feature = "pdfium_8179",
        feature = "pdfium_8125",
        feature = "pdfium_7881",
        feature = "pdfium_7763",
        feature = "pdfium_7543",
        feature = "pdfium_7350",
        feature = "pdfium_7215",
        feature = "pdfium_7123",
        feature = "pdfium_6996",
        feature = "pdfium_6721",
        feature = "pdfium_6666",
        feature = "pdfium_6611",
        feature = "pdfium_6569",
        feature = "pdfium_6555",
        feature = "pdfium_6490",
        feature = "pdfium_6406",
        feature = "pdfium_6337",
        feature = "pdfium_6295",
    ))]
    /// Attempts to load a Type 2 font file from the given reader whose glyphs are
    /// addressed by caller-chosen 16-bit character IDs (CIDs), returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// The font is embedded as a `Type0` font with a `CIDFontType2` descendant and
    /// `Identity-H` encoding. Unlike [PdfFonts::load_true_type_from_bytes], Pdfium does not
    /// derive the font's mappings from the font program; the caller supplies them:
    ///
    /// * `to_unicode_cmap` is the `ToUnicode` CMap program that maps each CID to the
    ///   Unicode text it represents. Text extraction, search, and copy-and-paste in
    ///   PDF viewers read this mapping.
    /// * `cid_to_gid_map` is the `CIDToGIDMap` stream data: one big-endian 16-bit glyph
    ///   index per CID, starting at CID 0.
    ///
    /// This allows text shaped outside Pdfium to be written as real text. Shaping can map
    /// several characters to one glyph (ligatures) or select glyphs a character map cannot
    /// reach (contextual forms in complex scripts). Neither can be expressed by
    /// [PdfPageTextObject::set_text], which looks each character up in the font's own
    /// character map. Write the CIDs into a text object with [PdfPageTextObject::set_charcodes].
    pub fn load_cid_type2_from_reader(
        &mut self,
        mut reader: impl Read,
        to_unicode_cmap: &str,
        cid_to_gid_map: &[u8],
    ) -> Result<PdfFontToken, PdfiumError> {
        let mut bytes = Vec::new();

        reader
            .read_to_end(&mut bytes)
            .map_err(PdfiumError::IoError)?;

        self.load_cid_type2_from_bytes(bytes.as_slice(), to_unicode_cmap, cid_to_gid_map)
    }

    /// Attempts to load a Type 2 font file from the given URL whose glyphs are
    /// addressed by caller-chosen 16-bit character IDs (CIDs), returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// The font is embedded as a `Type0` font with a `CIDFontType2` descendant and
    /// `Identity-H` encoding. Unlike [PdfFonts::load_true_type_from_bytes], Pdfium does not
    /// derive the font's mappings from the font program; the caller supplies them:
    ///
    /// * `to_unicode_cmap` is the `ToUnicode` CMap program that maps each CID to the
    ///   Unicode text it represents. Text extraction, search, and copy-and-paste in
    ///   PDF viewers read this mapping.
    /// * `cid_to_gid_map` is the `CIDToGIDMap` stream data: one big-endian 16-bit glyph
    ///   index per CID, starting at CID 0.
    ///
    /// This allows text shaped outside Pdfium to be written as real text. Shaping can map
    /// several characters to one glyph (ligatures) or select glyphs a character map cannot
    /// reach (contextual forms in complex scripts). Neither can be expressed by
    /// [PdfPageTextObject::set_text], which looks each character up in the font's own
    /// character map. Write the CIDs into a text object with [PdfPageTextObject::set_charcodes].
    ///
    /// This function is only available when compiling to WASM.
    #[cfg(all(
        any(doc, target_arch = "wasm32"),
        any(
            feature = "pdfium_future",
            feature = "pdfium_8179",
            feature = "pdfium_8125",
            feature = "pdfium_7881",
            feature = "pdfium_7763",
            feature = "pdfium_7543",
            feature = "pdfium_7350",
            feature = "pdfium_7215",
            feature = "pdfium_7123",
            feature = "pdfium_6996",
            feature = "pdfium_6721",
            feature = "pdfium_6666",
            feature = "pdfium_6611",
            feature = "pdfium_6569",
            feature = "pdfium_6555",
            feature = "pdfium_6490",
            feature = "pdfium_6406",
            feature = "pdfium_6337",
            feature = "pdfium_6295",
        )
    ))]
    pub async fn load_cid_type2_from_fetch(
        &mut self,
        url: impl ToString,
        to_unicode_cmap: &str,
        cid_to_gid_map: &[u8],
    ) -> Result<PdfFontToken, PdfiumError> {
        if let Some(window) = window() {
            let fetch_result = JsFuture::from(window.fetch_with_str(url.to_string().as_str()))
                .await
                .map_err(PdfiumError::WebSysFetchError)?;

            debug_assert!(fetch_result.is_instance_of::<Response>());

            let response: Response = fetch_result
                .dyn_into()
                .map_err(|_| PdfiumError::WebSysInvalidResponseError)?;

            let blob: Blob =
                JsFuture::from(response.blob().map_err(PdfiumError::WebSysFetchError)?)
                    .await
                    .map_err(PdfiumError::WebSysFetchError)?
                    .into();

            self.load_cid_type2_from_blob(blob, to_unicode_cmap, cid_to_gid_map)
                .await
        } else {
            Err(PdfiumError::WebSysWindowObjectNotAvailable)
        }
    }

    /// Attempts to load the given byte data as a Type 2 font file whose glyphs are
    /// addressed by caller-chosen 16-bit character IDs (CIDs), returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// The font is embedded as a `Type0` font with a `CIDFontType2` descendant and
    /// `Identity-H` encoding. Unlike [PdfFonts::load_true_type_from_bytes], Pdfium does not
    /// derive the font's mappings from the font program; the caller supplies them:
    ///
    /// * `to_unicode_cmap` is the `ToUnicode` CMap program that maps each CID to the
    ///   Unicode text it represents. Text extraction, search, and copy-and-paste in
    ///   PDF viewers read this mapping.
    /// * `cid_to_gid_map` is the `CIDToGIDMap` stream data: one big-endian 16-bit glyph
    ///   index per CID, starting at CID 0.
    ///
    /// This allows text shaped outside Pdfium to be written as real text. Shaping can map
    /// several characters to one glyph (ligatures) or select glyphs a character map cannot
    /// reach (contextual forms in complex scripts). Neither can be expressed by
    /// [PdfPageTextObject::set_text], which looks each character up in the font's own
    /// character map. Write the CIDs into a text object with [PdfPageTextObject::set_charcodes].
    ///
    /// This function is only available when compiling to WASM.
    #[cfg(all(
        any(doc, target_arch = "wasm32"),
        any(
            feature = "pdfium_future",
            feature = "pdfium_8179",
            feature = "pdfium_8125",
            feature = "pdfium_7881",
            feature = "pdfium_7763",
            feature = "pdfium_7543",
            feature = "pdfium_7350",
            feature = "pdfium_7215",
            feature = "pdfium_7123",
            feature = "pdfium_6996",
            feature = "pdfium_6721",
            feature = "pdfium_6666",
            feature = "pdfium_6611",
            feature = "pdfium_6569",
            feature = "pdfium_6555",
            feature = "pdfium_6490",
            feature = "pdfium_6406",
            feature = "pdfium_6337",
            feature = "pdfium_6295",
        )
    ))]
    pub async fn load_cid_type2_from_blob(
        &mut self,
        blob: Blob,
        to_unicode_cmap: &str,
        cid_to_gid_map: &[u8],
    ) -> Result<PdfFontToken, PdfiumError> {
        let array_buffer: ArrayBuffer = JsFuture::from(blob.array_buffer())
            .await
            .map_err(PdfiumError::WebSysFetchError)?
            .into();

        let u8_array: Uint8Array = Uint8Array::new(&array_buffer);

        let bytes: Vec<u8> = u8_array.to_vec();

        self.load_cid_type2_from_bytes(bytes.as_slice(), to_unicode_cmap, cid_to_gid_map)
    }

    #[cfg(any(
        feature = "pdfium_future",
        feature = "pdfium_8179",
        feature = "pdfium_8125",
        feature = "pdfium_7881",
        feature = "pdfium_7763",
        feature = "pdfium_7543",
        feature = "pdfium_7350",
        feature = "pdfium_7215",
        feature = "pdfium_7123",
        feature = "pdfium_6996",
        feature = "pdfium_6721",
        feature = "pdfium_6666",
        feature = "pdfium_6611",
        feature = "pdfium_6569",
        feature = "pdfium_6555",
        feature = "pdfium_6490",
        feature = "pdfium_6406",
        feature = "pdfium_6337",
        feature = "pdfium_6295",
    ))]
    /// Attempts to load the given byte data as a Type 2 font file whose glyphs are
    /// addressed by caller-chosen 16-bit character IDs (CIDs), returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// The font is embedded as a `Type0` font with a `CIDFontType2` descendant and
    /// `Identity-H` encoding. Unlike [PdfFonts::load_true_type_from_bytes], Pdfium does not
    /// derive the font's mappings from the font program; the caller supplies them:
    ///
    /// * `to_unicode_cmap` is the `ToUnicode` CMap program that maps each CID to the
    ///   Unicode text it represents. Text extraction, search, and copy-and-paste in
    ///   PDF viewers read this mapping.
    /// * `cid_to_gid_map` is the `CIDToGIDMap` stream data: one big-endian 16-bit glyph
    ///   index per CID, starting at CID 0.
    ///
    /// This allows text shaped outside Pdfium to be written as real text. Shaping can map
    /// several characters to one glyph (ligatures) or select glyphs a character map cannot
    /// reach (contextual forms in complex scripts). Neither can be expressed by
    /// [PdfPageTextObject::set_text], which looks each character up in the font's own
    /// character map. Write the CIDs into a text object with [PdfPageTextObject::set_charcodes].
    pub fn load_cid_type2_from_bytes(
        &mut self,
        font_data: &[u8],
        to_unicode_cmap: &str,
        cid_to_gid_map: &[u8],
    ) -> Result<PdfFontToken, PdfiumError> {
        let handle = unsafe {
            self.bindings().FPDFText_LoadCidType2Font(
                self.document_handle,
                font_data.as_ptr(),
                font_data.len() as u32,
                to_unicode_cmap,
                cid_to_gid_map.as_ptr(),
                cid_to_gid_map.len() as u32,
            )
        };

        if handle.is_null() {
            Err(PdfiumError::PdfiumLibraryInternalError(
                PdfiumInternalError::Unknown,
            ))
        } else {
            let font = PdfFont::from_pdfium(handle, None, true);

            let token = PdfFontToken::from_font(&font);

            self.fonts.insert(token, font);

            Ok(token)
        }
    }

    /// Attempts to load a TrueType font file from the given file path, returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// Set the `is_cid_font` parameter to `true` if the given font is keyed by a
    /// 16-bit character ID (CID), indicating that it supports an extended glyphset of
    /// 65,535 glyphs. This is typically the case with fonts that support Asian character sets
    /// or right-to-left languages.
    ///
    /// This function is not available when compiling to WASM. You have several options for
    /// loading font data in WASM:
    /// * Use the [PdfFonts::load_true_type_from_fetch()] function to download font data from a
    ///   URL using the browser's built-in `fetch()` API. This function is only available when
    ///   compiling to WASM.
    /// * Use the [PdfFonts::load_true_type_from_blob()] function to load font data from a
    ///   Javascript `File` or `Blob` object (such as a `File` object returned from an HTML
    ///   `<input type="file">` element). This function is only available when compiling to WASM.
    /// * Use the [PdfFonts::load_true_type_from_reader()] function to load font data from any
    ///   valid Rust reader.
    /// * Use another method to retrieve the bytes of the target font over the network,
    ///   then load those bytes into Pdfium using the [PdfFonts::load_true_type_from_bytes()] function.
    /// * Embed the bytes of the desired font directly into the compiled WASM module
    ///   using the `include_bytes!()` macro.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_true_type_from_file(
        &mut self,
        path: &(impl AsRef<Path> + ?Sized),
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        self.load_true_type_from_reader(
            File::open(path).map_err(PdfiumError::IoError)?,
            is_cid_font,
        )
    }

    /// Attempts to load a TrueType font file from the given reader, returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// Set the `is_cid_font` parameter to `true` if the given font is keyed by a
    /// 16-bit character ID (CID), indicating that it supports an extended glyphset of
    /// 65,535 glyphs. This is typically the case with fonts that support Asian character sets
    /// or right-to-left languages.
    pub fn load_true_type_from_reader(
        &mut self,
        mut reader: impl Read,
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        let mut bytes = Vec::new();

        reader
            .read_to_end(&mut bytes)
            .map_err(PdfiumError::IoError)?;

        self.load_true_type_from_bytes(bytes.as_slice(), is_cid_font)
    }

    /// Attempts to load a TrueType font file from the given URL, returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// The Javascript `fetch()` API is used to download data over the network.
    ///
    /// Set the `is_cid_font` parameter to `true` if the given font is keyed by a
    /// 16-bit character ID (CID), indicating that it supports an extended glyphset of
    /// 65,535 glyphs. This is typically the case with fonts that support Asian character sets
    /// or right-to-left languages.
    ///
    /// This function is only available when compiling to WASM.
    #[cfg(any(doc, target_arch = "wasm32"))]
    pub async fn load_true_type_from_fetch(
        &mut self,
        url: impl ToString,
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        if let Some(window) = window() {
            let fetch_result = JsFuture::from(window.fetch_with_str(url.to_string().as_str()))
                .await
                .map_err(PdfiumError::WebSysFetchError)?;

            debug_assert!(fetch_result.is_instance_of::<Response>());

            let response: Response = fetch_result
                .dyn_into()
                .map_err(|_| PdfiumError::WebSysInvalidResponseError)?;

            let blob: Blob =
                JsFuture::from(response.blob().map_err(PdfiumError::WebSysFetchError)?)
                    .await
                    .map_err(PdfiumError::WebSysFetchError)?
                    .into();

            self.load_true_type_from_blob(blob, is_cid_font).await
        } else {
            Err(PdfiumError::WebSysWindowObjectNotAvailable)
        }
    }

    /// Attempts to load a TrueType font from the given `Blob`, returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// A `File` object returned from a `FileList` is a suitable `Blob`:
    ///
    /// ```text
    /// <input id="filePicker" type="file">
    ///
    /// const file = document.getElementById('filePicker').files[0];
    /// ```
    ///
    /// Set the `is_cid_font` parameter to `true` if the given font is keyed by a
    /// 16-bit character ID (CID), indicating that it supports an extended glyphset of
    /// 65,535 glyphs. This is typically the case with fonts that support Asian character sets
    /// or right-to-left languages.
    ///
    /// This function is only available when compiling to WASM.
    #[cfg(any(doc, target_arch = "wasm32"))]
    pub async fn load_true_type_from_blob(
        &mut self,
        blob: Blob,
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        let array_buffer: ArrayBuffer = JsFuture::from(blob.array_buffer())
            .await
            .map_err(PdfiumError::WebSysFetchError)?
            .into();

        let u8_array: Uint8Array = Uint8Array::new(&array_buffer);

        let bytes: Vec<u8> = u8_array.to_vec();

        self.load_true_type_from_bytes(bytes.as_slice(), is_cid_font)
    }

    /// Attempts to load the given byte data as a TrueType font file, returning a reusable
    /// [PdfFontToken] if the font was successfully loaded.
    ///
    /// Set the `is_cid_font` parameter to `true` if the given font is keyed by a
    /// 16-bit character ID (CID), indicating that it supports an extended glyphset of
    /// 65,535 glyphs. This is typically the case with fonts that support Asian character sets
    /// or right-to-left languages.
    pub fn load_true_type_from_bytes(
        &mut self,
        font_data: &[u8],
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        self.new_font_from_bytes(font_data, FPDF_FONT_TRUETYPE, is_cid_font)
    }

    #[inline]
    fn new_font_from_bytes(
        &mut self,
        font_data: &[u8],
        font_type: c_uint,
        is_cid_font: bool,
    ) -> Result<PdfFontToken, PdfiumError> {
        let handle = unsafe {
            self.bindings().FPDFText_LoadFont(
                self.document_handle,
                font_data.as_ptr(),
                font_data.len() as c_uint,
                font_type as c_int,
                self.bindings().bool_to_pdfium(is_cid_font),
            )
        };

        if handle.is_null() {
            Err(PdfiumError::PdfiumLibraryInternalError(
                PdfiumInternalError::Unknown,
            ))
        } else {
            let font = PdfFont::from_pdfium(handle, None, true);

            let token = PdfFontToken::from_font(&font);

            self.fonts.insert(token, font);

            Ok(token)
        }
    }

    /// Returns a reference to the [PdfFont] associated with the given [PdfFontToken], if any.
    #[inline]
    pub fn get(&self, token: PdfFontToken) -> Option<&PdfFont<'_>> {
        self.fonts.get(&token)
    }

    /// Drops every font in this registry, releasing each font's `FPDF_FONT` handle.
    ///
    /// This MUST be called before `FPDF_CloseDocument()`: calling `FPDFFont_Close()`
    /// on a font whose owning document has already been closed reads freed memory
    /// inside Pdfium, corrupting the heap. See `PdfDocument::drop()`.
    #[inline]
    pub(crate) fn clear(&mut self) {
        self.fonts.clear();
    }
}

impl<'a> PdfiumLibraryBindingsAccessor<'a> for PdfFonts<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Send for PdfFonts<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Sync for PdfFonts<'a> {}
