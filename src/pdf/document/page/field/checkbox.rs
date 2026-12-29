//! Defines the [PdfFormCheckboxField] struct, exposing functionality related to a single
//! form field of type [PdfFormFieldType::Checkbox].

use std::marker::PhantomData;

use crate::bindgen::{FPDF_ANNOTATION, FPDF_FORMHANDLE};
use crate::error::PdfiumError;
use crate::pdf::document::page::field::private::internal::PdfFormFieldPrivate;
use crate::pdfium::PdfiumLibraryBindingsAccessor;

#[cfg(doc)]
use {
    crate::pdf::document::form::PdfForm,
    crate::pdf::document::page::annotation::PdfPageAnnotationType,
    crate::pdf::document::page::field::{PdfFormField, PdfFormFieldType},
};

/// A single [PdfFormField] of type [PdfFormFieldType::Checkbox]. The form field object defines
/// an interactive checkbox widget that can be toggled by the user.
///
/// Form fields in Pdfium are wrapped inside page annotations of type [PdfPageAnnotationType::Widget]
/// or [PdfPageAnnotationType::XfaWidget]. User-specified values can be retrieved directly from
/// each form field object by unwrapping the form field from the annotation, or in bulk from the
/// [PdfForm::field_values()] function.
pub struct PdfFormCheckboxField<'a> {
    form_handle: FPDF_FORMHANDLE,
    annotation_handle: FPDF_ANNOTATION,
    lifetime: PhantomData<&'a FPDF_ANNOTATION>,
}

impl<'a> PdfFormCheckboxField<'a> {
    #[inline]
    pub(crate) fn from_pdfium(
        form_handle: FPDF_FORMHANDLE,
        annotation_handle: FPDF_ANNOTATION,
    ) -> Self {
        PdfFormCheckboxField {
            form_handle,
            annotation_handle,
            lifetime: PhantomData,
        }
    }

    /// Returns the index of this [PdfFormCheckboxField] in its control group.
    ///
    /// Control groups are used to group related interactive fields together. Checkboxes and
    /// radio buttons can be grouped such that only a single button can be selected within
    /// the control group. Each field within the group has a unique group index.
    #[inline]
    pub fn index_in_group(&self) -> u32 {
        self.index_in_group_impl()
    }

    /// Returns the value set for the control group containing this [PdfFormCheckboxField].
    ///
    /// Control groups are used to group related interactive fields together. Checkboxes and
    /// radio buttons can be grouped such that only a single button can be selected within
    /// the control group. In this case, a single value can be shared by the group, indicating
    /// the value of the currently selected field within the group.
    #[inline]
    pub fn group_value(&self) -> Option<String> {
        self.value_impl()
    }

    /// Returns `true` if this [PdfFormCheckboxField] object has its checkbox checked.
    #[inline]
    pub fn is_checked(&self) -> Result<bool, PdfiumError> {
        // The PDF Reference manual, version 1.7, states that an appearance stream of "Yes"
        // can be used to indicate a selected checkbox. This is only a recommendation; the
        // name of the selected state can be chosen freely, whereas the name of the unselected
        // state is always "Off". Pdfium's FPDFAnnot_IsChecked()
        // function doesn't account for appearance streams, so we check the currently set
        // appearance stream ourselves.

        match self.appearance_stream_impl().as_ref() {
            Some(appearance_stream) => {
                // Appearance streams are in use. Any appearance stream other than "Off"
                // indicates a selected checkbox.

                Ok(appearance_stream != "Off" && appearance_stream != "/Off")
            }
            None => {
                // Appearance streams are not in use. We can fall back to using Pdfium's
                // FPDFAnnot_IsChecked() implementation.

                match self.is_checked_impl() {
                    Ok(true) => Ok(true),
                    Ok(false) => match self.group_value() {
                        Some(value) => Ok(value == "Yes"),
                        _ => Ok(false),
                    },
                    Err(err) => match self.group_value() {
                        Some(value) => Ok(value == "Yes"),
                        _ => Err(err),
                    },
                }
            }
        }
    }

    /// Checks or clears the checkbox of this [PdfFormCheckboxField] object.
    #[inline]
    pub fn set_checked(&mut self, is_checked: bool) -> Result<(), PdfiumError> {
        // The manner in which we apply the value varies slightly depending on
        // whether or not appearance streams are in use.

        match self.appearance_stream_impl() {
            Some(_) => {
                // Appearance streams are in use. We must set both the value and
                // the in-use appearance stream for the checkbox.

                self.set_string_value("AS", if is_checked { "/Yes" } else { "/Off" })?;
                self.set_value_impl(if is_checked { "/Yes" } else { "/Off" })
            }
            None => {
                // Appearance streams are not in use.

                self.set_value_impl(if is_checked { "Yes" } else { "Off" })
            }
        }
    }
}

impl<'a> PdfFormFieldPrivate<'a> for PdfFormCheckboxField<'a> {
    #[inline]
    fn form_handle(&self) -> FPDF_FORMHANDLE {
        self.form_handle
    }

    #[inline]
    fn annotation_handle(&self) -> FPDF_ANNOTATION {
        self.annotation_handle
    }
}

impl<'a> PdfiumLibraryBindingsAccessor<'a> for PdfFormCheckboxField<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Send for PdfFormCheckboxField<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Sync for PdfFormCheckboxField<'a> {}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    // Three checkboxes. The "on" state of the first two is named "On" rather than "Yes".
    const CHECKBOXES: &str = "%PDF-1.7
1 0 obj <</Type/Catalog/Pages 2 0 R/AcroForm<</Fields[4 0 R 5 0 R 6 0 R]>>>> endobj
2 0 obj <</Type/Pages/Kids[3 0 R]/Count 1>> endobj
3 0 obj <</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]/Annots[4 0 R 5 0 R 6 0 R]>> endobj
4 0 obj <</Type/Annot/Subtype/Widget/FT/Btn/T(on)/V/On/AS/On/Rect[10 10 20 20]/AP<</N<</On 7 0 R/Off 7 0 R>>>>>> endobj
5 0 obj <</Type/Annot/Subtype/Widget/FT/Btn/T(off)/V/Off/AS/Off/Rect[10 30 20 40]/AP<</N<</On 7 0 R/Off 7 0 R>>>>>> endobj
6 0 obj <</Type/Annot/Subtype/Widget/FT/Btn/T(yes)/V/Yes/AS/Yes/Rect[10 50 20 60]/AP<</N<</Yes 7 0 R/Off 7 0 R>>>>>> endobj
7 0 obj <</Type/XObject/Subtype/Form/BBox[0 0 10 10]/Length 0>>
stream

endstream endobj
trailer <</Size 8/Root 1 0 R>>
%%EOF";

    #[test]
    fn test_is_checked_with_custom_on_state_name() -> Result<(), PdfiumError> {
        let pdfium = Pdfium::default();

        let document = pdfium.load_pdf_from_byte_slice(CHECKBOXES.as_bytes(), None)?;

        let values = document.form().unwrap().field_values(document.pages());

        assert_eq!(values["on"].as_deref(), Some("true"));
        assert_eq!(values["off"].as_deref(), Some("false"));
        assert_eq!(values["yes"].as_deref(), Some("true"));

        Ok(())
    }
}
