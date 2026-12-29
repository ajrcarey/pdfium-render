//! Defines the [PdfPageLinks] struct, exposing functionality related to the
//! links contained within a single `PdfPage`.

use crate::bindgen::{FPDF_DOCUMENT, FPDF_PAGE};
use crate::error::PdfiumError;
use crate::pdf::link::PdfLink;
use crate::pdf::points::PdfPoints;
use crate::pdfium::PdfiumLibraryBindingsAccessor;
use std::marker::PhantomData;
use std::ops::{Range, RangeInclusive};
use std::os::raw::c_int;
use std::ptr::null_mut;

/// The zero-based index of a single [PdfLink] inside its containing [PdfPageLinks] collection.
pub type PdfPageLinkIndex = usize;

/// The links contained within a single `PdfPage`.
pub struct PdfPageLinks<'a> {
    page_handle: FPDF_PAGE,
    document_handle: FPDF_DOCUMENT,
    lifetime: PhantomData<&'a FPDF_PAGE>,
}

impl<'a> PdfPageLinks<'a> {
    #[inline]
    pub(crate) fn from_pdfium(page_handle: FPDF_PAGE, document_handle: FPDF_DOCUMENT) -> Self {
        PdfPageLinks {
            page_handle,
            document_handle,
            lifetime: PhantomData,
        }
    }

    /// Returns the number of links in this [PdfPageLinks] collection.
    #[inline]
    pub fn len(&self) -> PdfPageLinkIndex {
        // Since there is no FPDF_* function to return the number of links contained in a page,
        // we must explore the entire collection. Links share the page's annotations array with
        // all other types of annotations, so the position of a link in that array says nothing
        // about how many links precede it; each link must be visited in turn.

        self.iter().count()
    }

    /// Returns `true` if this [PdfPageLinks] collection is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns a Range from `0..(number of links)` for this [PdfPageLinks] collection.
    #[inline]
    pub fn as_range(&self) -> Range<PdfPageLinkIndex> {
        0..self.len()
    }

    /// Returns an inclusive Range from `0..=(number of links - 1)` for this [PdfPageLinks] collection.
    #[inline]
    pub fn as_range_inclusive(&self) -> RangeInclusive<PdfPageLinkIndex> {
        if self.is_empty() {
            0..=0
        } else {
            0..=(self.len() - 1)
        }
    }

    /// Returns a single [PdfLink] from this [PdfPageLinks] collection.
    pub fn get(&'a self, index: PdfPageLinkIndex) -> Result<PdfLink<'a>, PdfiumError> {
        self.iter()
            .nth(index)
            .ok_or(PdfiumError::LinkIndexOutOfBounds)
    }

    /// Returns the first link at or after the given position in the containing page's annotations
    /// array, if any, and advances the given position past the returned link.
    fn get_next_from_position(&self, position: &mut c_int) -> Option<PdfLink<'a>> {
        let mut handle = null_mut();

        if self.bindings().is_true(unsafe {
            self.bindings()
                .FPDFLink_Enumerate(self.page_handle, position, &mut handle)
        }) && !handle.is_null()
        {
            Some(PdfLink::from_pdfium(handle, self.document_handle))
        } else {
            None
        }
    }

    /// Returns the first [PdfLink] object in this [PdfPageLinks] collection.
    #[inline]
    pub fn first(&'a self) -> Result<PdfLink<'a>, PdfiumError> {
        self.get(0)
            .map_err(|_| PdfiumError::NoPageLinksInCollection)
    }

    /// Returns the last [PdfLink] object in this [PdfPageLinks] collection.
    #[inline]
    pub fn last(&'a self) -> Result<PdfLink<'a>, PdfiumError> {
        self.iter()
            .last()
            .ok_or(PdfiumError::NoPageLinksInCollection)
    }

    /// Returns the [PdfLink] object at the given position on the containing page, if any.
    pub fn link_at_point(&self, x: PdfPoints, y: PdfPoints) -> Option<PdfLink<'_>> {
        let handle = unsafe {
            self.bindings().FPDFLink_GetLinkAtPoint(
                self.page_handle,
                x.value as f64,
                y.value as f64,
            )
        };

        if handle.is_null() {
            None
        } else {
            Some(PdfLink::from_pdfium(handle, self.document_handle))
        }
    }

    /// Returns an iterator over all the [PdfLink] objects in this [PdfPageLinks] collection.
    #[inline]
    pub fn iter(&self) -> PdfPageLinksIterator<'_> {
        PdfPageLinksIterator::new(self)
    }
}

impl<'a> PdfiumLibraryBindingsAccessor<'a> for PdfPageLinks<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Send for PdfPageLinks<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Sync for PdfPageLinks<'a> {}

/// An iterator over all the [PdfLink] objects in a [PdfPageLinksIterator] collection.
pub struct PdfPageLinksIterator<'a> {
    links: &'a PdfPageLinks<'a>,

    // The position in the page's annotations array from which to search for the next link.
    // This is not the same as the index of the next link, since the annotations array can
    // contain annotations that are not links.
    next_position: c_int,
}

impl<'a> PdfPageLinksIterator<'a> {
    #[inline]
    pub(crate) fn new(links: &'a PdfPageLinks<'a>) -> Self {
        PdfPageLinksIterator {
            links,
            next_position: 0,
        }
    }
}

impl<'a> Iterator for PdfPageLinksIterator<'a> {
    type Item = PdfLink<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.links.get_next_from_position(&mut self.next_position)
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    // A single page containing two links, interspersed with annotations that are not links.
    const LINKS_AND_OTHER_ANNOTATIONS: &str = "%PDF-1.7
1 0 obj <</Type/Catalog/Pages 2 0 R>> endobj
2 0 obj <</Type/Pages/Kids[3 0 R]/Count 1>> endobj
3 0 obj <</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]/Annots[4 0 R 5 0 R 6 0 R 7 0 R 8 0 R]>> endobj
4 0 obj <</Type/Annot/Subtype/Text/Rect[10 10 30 30]/Contents(one)>> endobj
5 0 obj <</Type/Annot/Subtype/Text/Rect[10 40 30 60]/Contents(two)>> endobj
6 0 obj <</Type/Annot/Subtype/Link/Rect[50 10 90 30]/A<</S/URI/URI(https://example.com/a)>>>> endobj
7 0 obj <</Type/Annot/Subtype/Text/Rect[10 70 30 90]/Contents(three)>> endobj
8 0 obj <</Type/Annot/Subtype/Link/Rect[50 40 90 60]/A<</S/URI/URI(https://example.com/b)>>>> endobj
trailer <</Size 9/Root 1 0 R>>
%%EOF";

    fn uri(link: &PdfLink) -> String {
        link.action()
            .unwrap()
            .as_uri_action()
            .unwrap()
            .uri()
            .unwrap()
    }

    #[test]
    fn test_links_are_not_repeated_when_page_contains_other_annotations() -> Result<(), PdfiumError>
    {
        let pdfium = Pdfium::default();

        let document =
            pdfium.load_pdf_from_byte_slice(LINKS_AND_OTHER_ANNOTATIONS.as_bytes(), None)?;

        let page = document.pages().get(0)?;

        let links = page.links();

        assert_eq!(links.len(), 2);
        assert_eq!(links.as_range(), 0..2);

        assert_eq!(
            links.iter().map(|link| uri(&link)).collect::<Vec<_>>(),
            ["https://example.com/a", "https://example.com/b"]
        );

        assert_eq!(uri(&links.get(0)?), "https://example.com/a");
        assert_eq!(uri(&links.get(1)?), "https://example.com/b");
        assert!(links.get(2).is_err());

        assert_eq!(uri(&links.first()?), "https://example.com/a");
        assert_eq!(uri(&links.last()?), "https://example.com/b");

        Ok(())
    }

    #[test]
    fn test_page_without_links() -> Result<(), PdfiumError> {
        let pdfium = Pdfium::default();

        let mut document = pdfium.create_new_pdf()?;

        let page = document
            .pages_mut()
            .create_page_at_start(PdfPagePaperSize::a4())?;

        assert!(page.links().is_empty());
        assert!(page.links().first().is_err());
        assert!(page.links().last().is_err());

        Ok(())
    }
}
