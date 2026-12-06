//! Defines the [PdfPageStructureElement] struct, a single element within a tree of elements
//! that together describe the logical hierarchy of a single [PdfPage].

use crate::{bindgen::FPDF_STRUCTELEMENT, pdfium::PdfiumLibraryBindingsAccessor};
use std::marker::PhantomData;

#[cfg(doc)]
use crate::pdf::document::page::PdfPage;

pub struct PdfPageStructureElement<'a> {
    handle: FPDF_STRUCTELEMENT,
    lifetime: PhantomData<&'a FPDF_STRUCTELEMENT>,
}

impl<'a> PdfPageStructureElement<'a> {
    pub(crate) fn from_pdfium(handle: FPDF_STRUCTELEMENT) -> Self {
        PdfPageStructureElement {
            handle,
            lifetime: PhantomData,
        }
    }
}

impl<'a> PdfiumLibraryBindingsAccessor<'a> for PdfPageStructureElement<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Send for PdfPageStructureElement<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Sync for PdfPageStructureElement<'a> {}
