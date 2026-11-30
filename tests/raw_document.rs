#![cfg(not(target_arch = "wasm32"))]

use pdfium_render::prelude::*;

#[test]
fn load_pdf_from_raw() -> Result<(), PdfiumError> {
    let pdfium = Pdfium::default();
    let bytes = std::fs::read("./test/page-sizes-test.pdf").map_err(PdfiumError::IoError)?;

    // Keep the backing buffer alive until the adopted document is dropped.
    let handle = unsafe { pdfium.bindings().FPDF_LoadMemDocument64(&bytes, None) };
    let document = unsafe { pdfium.load_pdf_from_raw(handle) }?;

    assert_eq!(document.pages().len(), 5);

    Ok(())
}

#[test]
fn load_pdf_from_raw_reports_load_failure() {
    let pdfium = Pdfium::default();
    let handle = unsafe { pdfium.bindings().FPDF_LoadMemDocument64(&[], None) };

    assert!(handle.is_null());
    assert!(unsafe { pdfium.load_pdf_from_raw(handle) }.is_err());
}
