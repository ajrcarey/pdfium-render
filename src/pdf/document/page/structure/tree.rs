//! Defines the [PdfStructureTree] struct, the root element of a tree of elements that
//! together describe the logical hierarchy of a single [PdfPage].

use crate::bindgen::{FPDF_PAGE, FPDF_STRUCTTREE};
use crate::error::{PdfiumError, PdfiumInternalError};
use crate::pdf::document::page::structure::element::PdfPageStructureElement;
use crate::pdfium::PdfiumLibraryBindingsAccessor;
use std::marker::PhantomData;
use std::ops::{Range, RangeInclusive};
use std::os::raw::c_int;

use once_cell::sync::OnceCell;

#[cfg(doc)]
use crate::pdf::document::page::PdfPage;

/// The zero-based index of a single [PdfPageStructureElement] inside its containing [PdfPageStructureTree].
pub type PdfPageStructureElementIndex = c_int;

/// The root element of a tree of elements that together describe the logical hierarchy
/// of a single [PdfPage].
///
/// More information on the structure tree can be found in The PDF Reference, Sixth Edition,
/// in Section 10.6.1, beginning on page 856.
pub struct PdfPageStructureTree<'a> {
    page_handle: FPDF_PAGE,
    tree_handle: OnceCell<FPDF_STRUCTTREE>,
    lifetime: PhantomData<&'a FPDF_STRUCTTREE>,
}

impl<'a> PdfPageStructureTree<'a> {
    pub(crate) fn from_pdfium(page_handle: FPDF_PAGE) -> Self {
        PdfPageStructureTree {
            page_handle,

            // Avoid opening the structure tree immediately; there is a performance cost
            // to doing so, which we only want to incur if the user actually wants to
            // walk the tree. See: https://github.com/ajrcarey/pdfium-render/issues/280
            tree_handle: OnceCell::new(),

            lifetime: PhantomData,
        }
    }

    /// Returns the internal `FPDF_STRUCTTREE` handle for this [PdfPageStructureTree].
    #[inline]
    pub(crate) fn handle(&self) -> FPDF_STRUCTTREE {
        *self
            .tree_handle
            .get_or_init(|| unsafe { self.bindings().FPDF_StructTree_GetForPage(self.page_handle) })
    }

    /// Returns the number of elements in this [PdfPageStructureTree].
    pub fn len(&self) -> PdfPageStructureElementIndex {
        unsafe { self.bindings().FPDF_StructTree_CountChildren(self.handle()) }
    }

    /// Returns `true` if this [PdfPageStructureTree] is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns a Range from `0..(number of elements)` for this [PdfPageStructureTree].
    #[inline]
    pub fn as_range(&self) -> Range<PdfPageStructureElementIndex> {
        0..self.len()
    }

    /// Returns an inclusive Range from `0..=(number of elements - 1)` for this [PdfPageStructureTree].
    #[inline]
    pub fn as_range_inclusive(&self) -> RangeInclusive<PdfPageStructureElementIndex> {
        if self.is_empty() {
            0..=0
        } else {
            0..=(self.len() - 1)
        }
    }

    /// Returns a single [PdfPageStructureElement] from this [PdfPageStructureTree].
    pub fn get(
        &self,
        index: PdfPageStructureElementIndex,
    ) -> Result<PdfPageStructureElement<'a>, PdfiumError> {
        if index >= self.len() {
            return Err(PdfiumError::PageStructureElementIndexOutOfBounds);
        }

        let element_handle = unsafe {
            self.bindings()
                .FPDF_StructTree_GetChildAtIndex(self.handle(), index)
        };

        if element_handle.is_null() {
            Err(PdfiumError::PdfiumLibraryInternalError(
                PdfiumInternalError::Unknown,
            ))
        } else {
            Ok(PdfPageStructureElement::from_pdfium(element_handle))
        }
    }

    /// Returns an iterator over all the elements in this [PdfPageStructureTree] collection.
    #[inline]
    pub fn iter(&self) -> PdfPageStructureTreeIterator<'_> {
        PdfPageStructureTreeIterator::new(self)
    }
}

impl<'a> Drop for PdfPageStructureTree<'a> {
    /// Closes this [PdfPageStructureTree], releasing held memory.
    #[inline]
    fn drop(&mut self) {
        // Only drop the structure tree if it's been initialized.

        if let Some(handle) = self.tree_handle.get() {
            unsafe {
                self.bindings().FPDF_StructTree_Close(*handle);
            }
        }
    }
}

impl<'a> PdfiumLibraryBindingsAccessor<'a> for PdfPageStructureTree<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Send for PdfPageStructureTree<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Sync for PdfPageStructureTree<'a> {}

/// An iterator over all the [PdfPageStructureElement] objects in a [PdfPageStructureTree].
pub struct PdfPageStructureTreeIterator<'a> {
    tree: &'a PdfPageStructureTree<'a>,
    next_index: PdfPageStructureElementIndex,
}

impl<'a> PdfPageStructureTreeIterator<'a> {
    #[inline]
    pub(crate) fn new(tree: &'a PdfPageStructureTree<'a>) -> Self {
        PdfPageStructureTreeIterator {
            tree,
            next_index: 0,
        }
    }
}

impl<'a> Iterator for PdfPageStructureTreeIterator<'a> {
    type Item = PdfPageStructureElement<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let next = self.tree.get(self.next_index);

        self.next_index += 1;

        next.ok()
    }
}
