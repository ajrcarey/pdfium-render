//! Defines the [PdfSignature] struct, exposing functionality related to a single
//! digital signature in a `PdfSignatures` collection.

use crate::bindgen::FPDF_SIGNATURE;
use crate::error::{PdfiumError, PdfiumInternalError};
use crate::pdfium::PdfiumLibraryBindingsAccessor;
use crate::utils::mem::create_byte_buffer;
use crate::utils::utf16le::get_string_from_pdfium_utf16le_bytes;
use std::ffi::CString;
use std::marker::PhantomData;
use std::os::raw::{c_char, c_int, c_uint, c_void};

#[cfg(doc)]
use crate::pdf::document::PdfDocument;

/// The modification detection permission (MDP) applicable to a single digital signature
/// in a [PdfDocument].
///
/// For more information on MDP, refer to "DocMDP" in Section 8.7.1 on page 731 of
/// The PDF Reference, Sixth Edition. The permission levels in this enumeration
/// correspond to those listed in table 8.104 on page 733.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum PdfSignatureModificationDetectionPermission {
    /// MDP access permission level 1: no changes to the document are permitted;
    /// any change to the document invalidates the signature.
    Mdp1,

    /// MDP access permission level 2: permitted changes are filling in forms,
    /// instantiating page templates, and signing; other changes invalidate the signature.
    Mdp2,

    /// MDP access permission level 3: permitted changes are the same as for level 2,
    /// as well as annotation creation, deletion, and modification; other changes
    /// invalidate the signature.
    Mdp3,
}

impl PdfSignatureModificationDetectionPermission {
    #[inline]
    pub(crate) fn from_pdfium(raw: c_uint) -> Result<Self, PdfiumError> {
        match raw {
            0 => Err(PdfiumError::PdfiumLibraryInternalError(
                PdfiumInternalError::Unknown,
            )),
            1 => Ok(PdfSignatureModificationDetectionPermission::Mdp1),
            2 => Ok(PdfSignatureModificationDetectionPermission::Mdp2),
            3 => Ok(PdfSignatureModificationDetectionPermission::Mdp3),
            _ => Err(PdfiumError::UnknownPdfSignatureModificationDetectionPermissionLevel),
        }
    }
}

/// The digest algorithm used by a single digital signature in a [PdfDocument].
#[derive(Clone, Debug, PartialEq)]
pub enum PdfSignatureEncoding {
    AdobePkcs7Detached,
    AdobePkcs7Sha1,
    AdobeX509RsaSha1,
    EtsiCAdESDetached,
    Other(String),
}

impl PdfSignatureEncoding {
    #[inline]
    pub(crate) fn from_pdfium(encoding: String) -> PdfSignatureEncoding {
        match encoding.as_str() {
            "adbe.pkcs7.detached" => PdfSignatureEncoding::AdobePkcs7Detached,
            "adbe.pkcs7.sha1" => PdfSignatureEncoding::AdobePkcs7Sha1,
            "adbe.x509.rsa_sha1" => PdfSignatureEncoding::AdobeX509RsaSha1,
            "ETSI.CAdES.detached" => PdfSignatureEncoding::EtsiCAdESDetached,
            _ => PdfSignatureEncoding::Other(encoding),
        }
    }
}

/// A single byte offset and byte length pair that can be used during digest calculation
/// for a single digital signature in a [PdfDocument].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PdfSignatureByteRange {
    offset: usize,
    length: usize,
}

/// A single digital signature in a [PdfDocument].
pub struct PdfSignature<'a> {
    handle: FPDF_SIGNATURE,
    lifetime: PhantomData<&'a FPDF_SIGNATURE>,
}

impl<'a> PdfSignature<'a> {
    #[inline]
    pub(crate) fn from_pdfium(handle: FPDF_SIGNATURE) -> Self {
        PdfSignature {
            handle,
            lifetime: PhantomData,
        }
    }

    /// Returns the internal `FPDF_SIGNATURE` handle for this [PdfSignature].
    #[inline]
    pub(crate) fn handle(&self) -> FPDF_SIGNATURE {
        self.handle
    }

    /// Returns the raw byte data for this [PdfSignature].
    ///
    /// For public key signatures, the byte data is either a DER-encoded PKCS#1 binary or
    /// a DER-encoded PKCS#7 binary.
    pub fn bytes(&self) -> Vec<u8> {
        // Retrieving the byte data from Pdfium is a two-step operation. First, we call
        // FPDFSignatureObj_GetContents() with a null buffer; this will retrieve the length of
        // the reason text in bytes. If the length is zero, then there is no reason associated
        // with this signature.

        // If the length is non-zero, then we reserve a byte buffer of the given
        // length and call FPDFSignatureObj_GetContents() again with a pointer to the buffer;
        // this will write the reason text to the buffer in UTF16-LE format.

        let buffer_length = unsafe {
            self.bindings()
                .FPDFSignatureObj_GetContents(self.handle(), std::ptr::null_mut(), 0)
        };

        if buffer_length == 0 {
            // The signature is empty.

            return Vec::new();
        }

        let mut buffer = create_byte_buffer(buffer_length as usize);

        let result = unsafe {
            self.bindings().FPDFSignatureObj_GetContents(
                self.handle(),
                buffer.as_mut_ptr() as *mut c_void,
                buffer_length,
            )
        };

        assert_eq!(result, buffer_length);

        buffer
    }

    /// Returns the reason for the signing, if any, as a plain text description provided by the
    /// creator of this [PdfSignature].
    pub fn reason(&self) -> Option<String> {
        // Retrieving the reason from Pdfium is a two-step operation. First, we call
        // FPDFSignatureObj_GetReason() with a null buffer; this will retrieve the length of
        // the reason text in bytes. If the length is zero, then there is no reason associated
        // with this signature.

        // If the length is non-zero, then we reserve a byte buffer of the given
        // length and call FPDFSignatureObj_GetReason() again with a pointer to the buffer;
        // this will write the reason text to the buffer in UTF16-LE format.

        let buffer_length = unsafe {
            self.bindings()
                .FPDFSignatureObj_GetReason(self.handle, std::ptr::null_mut(), 0)
        };

        if buffer_length == 0 {
            // There is no reason given for this signature.

            return None;
        }

        let mut buffer = create_byte_buffer(buffer_length as usize);

        let result = unsafe {
            self.bindings().FPDFSignatureObj_GetReason(
                self.handle(),
                buffer.as_mut_ptr() as *mut c_void,
                buffer_length,
            )
        };

        assert_eq!(result, buffer_length);

        get_string_from_pdfium_utf16le_bytes(buffer)
    }

    /// Returns the date, if any, in plain text format as specified by the creator of this [PdfSignature].
    /// The format of the returned value is expected to be `D:YYYYMMDDHHMMSS+XX'YY'`, with precision
    /// to the second and timezone information included.
    ///
    /// This value should only be used if the date of signing is not available in the
    /// PKCS#7 digital signature.
    pub fn signing_date(&self) -> Option<String> {
        // Retrieving the signing date from Pdfium is a two-step operation. First, we call
        // FPDFSignatureObj_GetTime() with a null buffer; this will retrieve the length of
        // the timestamp in bytes. If the length is zero, then there is no timestamp associated
        // with this signature.

        // If the length is non-zero, then we reserve a byte buffer of the given
        // length and call FPDFSignatureObj_GetTime() again with a pointer to the buffer;
        // this will write the timestamp to the buffer as an array of 7-bit ASCII characters.

        let buffer_length = unsafe {
            self.bindings()
                .FPDFSignatureObj_GetTime(self.handle(), std::ptr::null_mut(), 0)
        };

        if buffer_length == 0 {
            // There is no timestamp given for this signature.

            return None;
        }

        let mut buffer = create_byte_buffer(buffer_length as usize);

        let result = unsafe {
            self.bindings().FPDFSignatureObj_GetTime(
                self.handle(),
                buffer.as_mut_ptr() as *mut c_char,
                buffer_length,
            )
        };

        assert_eq!(result, buffer_length);

        if let Ok(result) = CString::from_vec_with_nul(buffer) {
            result.into_string().ok()
        } else {
            None
        }
    }

    /// Returns the modification detection permission (MDP) applicable to this [PdfSignature],
    /// if available.
    ///
    /// For more information on MDP, refer to "DocMDP" in Section 8.7.1 on page 731 of
    /// The PDF Reference, Sixth Edition.
    pub fn modification_detection_permission(
        &self,
    ) -> Result<PdfSignatureModificationDetectionPermission, PdfiumError> {
        PdfSignatureModificationDetectionPermission::from_pdfium(unsafe {
            self.bindings()
                .FPDFSignatureObj_GetDocMDPPermission(self.handle)
        })
    }

    /// Returns the encoding of the signature value and key information in this
    /// signature object.
    ///
    /// For more information on signature encodings, refer to the "SubFilter" property in
    /// Section 8.7 on page 727 of The PDF Reference, Sixth Edition.
    pub fn encoding(&self) -> Result<PdfSignatureEncoding, PdfiumError> {
        // Retrieving the encoding from Pdfium is a two-step operation. First, we call
        // FPDFSignatureObj_GetSubFilter() with a null buffer; this will retrieve the length of
        // the encoding text in bytes. If the length is zero, then an error occurred.

        // If the length is non-zero, then we reserve a byte buffer of the given
        // length and call FPDFSignatureObj_GetSubFilter() again with a pointer to the buffer;
        // this will write the encoding text to the buffer in 7-bit ASCII format.
        let buffer_length = unsafe {
            self.bindings()
                .FPDFSignatureObj_GetSubFilter(self.handle(), std::ptr::null_mut(), 0)
        };

        if buffer_length == 0 {
            // An error occurred.

            return Err(PdfiumError::SignatureEncodingError);
        }

        let mut buffer = create_byte_buffer(buffer_length as usize);

        let result = unsafe {
            self.bindings().FPDFSignatureObj_GetSubFilter(
                self.handle(),
                buffer.as_mut_ptr() as *mut c_char,
                buffer_length,
            )
        };

        assert_eq!(result, buffer_length);

        if let Ok(result) = CString::from_vec_with_nul(buffer) {
            result
                .into_string()
                .map(PdfSignatureEncoding::from_pdfium)
                .map_err(|_| PdfiumError::SignatureEncodingError)
        } else {
            Err(PdfiumError::SignatureEncodingError)
        }
    }

    /// Returns the exact byte ranges for the digest calculation for this [PdfSignature].
    /// Multiple non-contiguous byte ranges are used to describe a digest that does not include
    /// the signature value returned by [PdfSignature::bytes].
    ///
    /// For more information on signature byte ranges, refer to the "ByteRange" property in
    /// Section 8.7 on page 728 of The PDF Reference, Sixth Edition.
    pub fn byte_range(&self) -> Result<Vec<PdfSignatureByteRange>, PdfiumError> {
        // Retrieving the byte range array from Pdfium is a two-step operation. First, we call
        // FPDFSignatureObj_GetByteRange() with a null buffer; this will retrieve the length of
        // the byte range array in bytes. If the length is zero, then an error occurred.

        // If the length is non-zero, then we reserve a byte buffer of the given
        // length and call FPDFSignatureObj_GetByteRange() again with a pointer to the buffer;
        // this will write the byte range array to the buffer.
        let buffer_length = unsafe {
            self.bindings()
                .FPDFSignatureObj_GetByteRange(self.handle(), std::ptr::null_mut(), 0)
        };

        if buffer_length == 0 {
            // An error occurred.

            return Err(PdfiumError::SignatureByteRangeError);
        }

        if buffer_length % 2 != 0 {
            // The array length is not an even number, and therefore cannot correctly represent
            // an array of pairs.

            return Err(PdfiumError::SignatureByteRangeError);
        }

        let mut buffer = create_byte_buffer(buffer_length as usize);

        let result = unsafe {
            self.bindings().FPDFSignatureObj_GetByteRange(
                self.handle(),
                buffer.as_mut_ptr() as *mut c_int,
                buffer_length,
            )
        };

        assert_eq!(result, buffer_length);

        Ok(buffer
            .chunks(2)
            .map(|chunk: &[u8]| PdfSignatureByteRange {
                offset: chunk[0] as usize,
                length: chunk[1] as usize,
            })
            .collect())
    }
}

impl<'a> PdfiumLibraryBindingsAccessor<'a> for PdfSignature<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Send for PdfSignature<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Sync for PdfSignature<'a> {}
