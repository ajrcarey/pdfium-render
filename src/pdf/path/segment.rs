//! Defines the [PdfPathSegment] struct, exposing functionality related to a single
//! path segment in a `PdfPathSegments` collection.

use crate::bindgen::{
    FPDF_PAGEOBJECT, FPDF_PATHSEGMENT, FPDF_SEGMENT_BEZIERTO, FPDF_SEGMENT_LINETO,
    FPDF_SEGMENT_MOVETO, FPDF_SEGMENT_UNKNOWN,
};
use crate::error::PdfiumError;
use crate::pdf::matrix::PdfMatrix;
use crate::pdf::path::segments::PdfPathSegmentIndex;
use crate::pdf::points::PdfPoints;
use crate::pdfium::PdfiumLibraryBindingsAccessor;
use std::marker::PhantomData;
use std::os::raw::c_float;

#[cfg(any(
    feature = "pdfium_future",
    feature = "pdfium_8179",
    feature = "pdfium_8125"
))]
use crate::bindgen::FS_POINTF;

/// The type of a single [PdfPathSegment].
#[derive(Debug, Copy, Clone, PartialOrd, PartialEq)]
pub enum PdfPathSegmentType {
    Unknown = FPDF_SEGMENT_UNKNOWN as isize,
    LineTo = FPDF_SEGMENT_LINETO as isize,
    BezierTo = FPDF_SEGMENT_BEZIERTO as isize,
    MoveTo = FPDF_SEGMENT_MOVETO as isize,
}

/// The Bézier control points for a cubic Bézier curve [PdfPathSegment].
pub struct PdfPathSegmentBezierControlPoints {
    x1: PdfPoints,
    y1: PdfPoints,
    x2: PdfPoints,
    y2: PdfPoints,
}

impl PdfPathSegmentBezierControlPoints {
    pub(crate) fn from_pdfium(
        first_control_point: FS_POINTF,
        second_control_point: FS_POINTF,
    ) -> Self {
        PdfPathSegmentBezierControlPoints {
            x1: PdfPoints::new(first_control_point.x),
            y1: PdfPoints::new(first_control_point.y),
            x2: PdfPoints::new(second_control_point.x),
            y2: PdfPoints::new(second_control_point.y),
        }
    }

    /// Returns the x coordinate of the first Bézier control point.
    pub fn x1(&self) -> PdfPoints {
        self.x1
    }

    /// Returns the y coordinate of the first Bézier control point.
    pub fn y1(&self) -> PdfPoints {
        self.y1
    }

    /// Returns the x coordinate of the second Bézier control point.
    pub fn x2(&self) -> PdfPoints {
        self.x2
    }

    /// Returns the y coordinate of the second Bézier control point.
    pub fn y2(&self) -> PdfPoints {
        self.y2
    }
}

impl PdfPathSegmentType {
    #[inline]
    pub(crate) fn from_pdfium(segment_type: i32) -> Result<PdfPathSegmentType, PdfiumError> {
        if segment_type == FPDF_SEGMENT_UNKNOWN {
            return Ok(PdfPathSegmentType::Unknown);
        }

        match segment_type as u32 {
            FPDF_SEGMENT_LINETO => Ok(PdfPathSegmentType::LineTo),
            FPDF_SEGMENT_BEZIERTO => Ok(PdfPathSegmentType::BezierTo),
            FPDF_SEGMENT_MOVETO => Ok(PdfPathSegmentType::MoveTo),
            _ => Err(PdfiumError::UnknownPathSegmentType),
        }
    }
}

/// A single [PdfPathSegment] in a `PdfPathSegments` collection.
pub struct PdfPathSegment<'a> {
    path_handle: Option<FPDF_PAGEOBJECT>,
    segment_handle: FPDF_PATHSEGMENT,
    segment_index_in_path: PdfPathSegmentIndex,
    matrix: Option<PdfMatrix>,
    lifetime: PhantomData<&'a FPDF_PATHSEGMENT>,
}

impl<'a> PdfPathSegment<'a> {
    #[inline]
    pub(crate) fn from_pdfium(
        path_handle: Option<FPDF_PAGEOBJECT>,
        segment_handle: FPDF_PATHSEGMENT,
        segment_index_in_path: PdfPathSegmentIndex,
        matrix: Option<PdfMatrix>,
    ) -> Self {
        Self {
            path_handle,
            segment_handle,
            segment_index_in_path,
            matrix,
            lifetime: PhantomData,
        }
    }

    /// Returns the internal `FPDF_PATHSEGMENT` handle for this [PdfPathSegment].
    #[inline]
    pub(crate) fn segment_handle(&self) -> FPDF_PATHSEGMENT {
        self.segment_handle
    }

    /// Returns the index of this [PdfPathSegment] in its containing path object.
    #[inline]
    pub(crate) fn segment_index_in_path(&self) -> PdfPathSegmentIndex {
        self.segment_index_in_path
    }

    /// Returns the [PdfPathSegmentType] of this [PdfPathSegment].
    #[inline]
    pub fn segment_type(&self) -> PdfPathSegmentType {
        PdfPathSegmentType::from_pdfium(unsafe {
            self.bindings()
                .FPDFPathSegment_GetType(self.segment_handle())
        })
        .unwrap_or(PdfPathSegmentType::Unknown)
    }

    /// Returns `true` if this [PdfPathSegment] closes the current sub-path.
    #[inline]
    pub fn is_close(&self) -> bool {
        self.bindings().is_true(unsafe {
            self.bindings()
                .FPDFPathSegment_GetClose(self.segment_handle())
        })
    }

    /// Returns the horizontal and vertical destination positions of this [PdfPathSegment].
    pub fn point(&self) -> (PdfPoints, PdfPoints) {
        let mut x: c_float = 0.0;

        let mut y: c_float = 0.0;

        if self.bindings().is_true(unsafe {
            self.bindings()
                .FPDFPathSegment_GetPoint(self.segment_handle(), &mut x, &mut y)
        }) {
            let x = PdfPoints::new(x as f32);

            let y = PdfPoints::new(y as f32);

            match self.matrix.as_ref() {
                None => (x, y),
                Some(matrix) => matrix.apply_to_points(x, y),
            }
        } else {
            (PdfPoints::ZERO, PdfPoints::ZERO)
        }
    }

    /// Returns the horizontal destination position of this [PdfPathSegment].
    #[inline]
    pub fn x(&self) -> PdfPoints {
        self.point().0
    }

    /// Returns the vertical destination position of this [PdfPathSegment].
    #[inline]
    pub fn y(&self) -> PdfPoints {
        self.point().1
    }

    #[cfg(any(
        feature = "pdfium_future",
        feature = "pdfium_8179",
        feature = "pdfium_8125"
    ))]
    /// Returns the Bézier control points for this [PdfPathSegment], assuming this segment
    /// is a cubic Bézier curve segment.
    pub fn bezier_control_points(&self) -> Result<PdfPathSegmentBezierControlPoints, PdfiumError> {
        match self.path_handle.as_ref() {
            Some(path_handle) => {
                let mut first_control_point = FS_POINTF { x: 0.0, y: 0.0 };
                let mut second_control_point = FS_POINTF { x: 0.0, y: 0.0 };

                if self.bindings().is_true(unsafe {
                    self.bindings().FPDFPath_GetBezierControlPoints(
                        *path_handle,
                        self.segment_index_in_path(),
                        &mut first_control_point,
                        &mut second_control_point,
                    )
                }) {
                    Ok(PdfPathSegmentBezierControlPoints::from_pdfium(
                        first_control_point,
                        second_control_point,
                    ))
                } else {
                    Err(PdfiumError::NoBezierControlPointsInPathSegment)
                }
            }
            _ => {
                // Control points are only available segments within a page path object.

                Err(PdfiumError::NoBezierControlPointsInPathSegment)
            }
        }
    }
}

impl<'a> PdfiumLibraryBindingsAccessor<'a> for PdfPathSegment<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Send for PdfPathSegment<'a> {}

#[cfg(feature = "thread_safe")]
unsafe impl<'a> Sync for PdfPathSegment<'a> {}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn test_point_transform() {
        let pdfium = Pdfium::default();

        let mut document = pdfium.create_new_pdf().unwrap();

        let mut page = document
            .pages_mut()
            .create_page_at_start(PdfPagePaperSize::a4())
            .unwrap();

        let object = page
            .objects_mut()
            .create_path_object_line(
                PdfPoints::new(100.0),
                PdfPoints::new(200.0),
                PdfPoints::new(300.0),
                PdfPoints::new(400.0),
                PdfColor::BEIGE,
                PdfPoints::new(1.0),
            )
            .unwrap();

        let delta_x = PdfPoints::new(50.0);
        let delta_y = PdfPoints::new(-25.0);

        let matrix = PdfMatrix::identity().translate(delta_x, delta_y).unwrap();

        let raw_segment_0 = object.as_path_object().unwrap().segments().get(0).unwrap();
        let raw_segment_1 = object.as_path_object().unwrap().segments().get(1).unwrap();

        let transformed_segment_0 = object
            .as_path_object()
            .unwrap()
            .segments()
            .transform(matrix)
            .get(0)
            .unwrap();

        let transformed_segment_1 = object
            .as_path_object()
            .unwrap()
            .segments()
            .transform(matrix)
            .get(1)
            .unwrap();

        assert_eq!(transformed_segment_0.x(), raw_segment_0.x() + delta_x);
        assert_eq!(transformed_segment_0.y(), raw_segment_0.y() + delta_y);
        assert_eq!(transformed_segment_1.x(), raw_segment_1.x() + delta_x);
        assert_eq!(transformed_segment_1.y(), raw_segment_1.y() + delta_y);
    }

    #[test]
    fn test_point_transform_during_iteration() {
        let pdfium = Pdfium::default();

        let mut document = pdfium.create_new_pdf().unwrap();

        let mut page = document
            .pages_mut()
            .create_page_at_start(PdfPagePaperSize::a4())
            .unwrap();

        let object = page
            .objects_mut()
            .create_path_object_line(
                PdfPoints::new(100.0),
                PdfPoints::new(200.0),
                PdfPoints::new(300.0),
                PdfPoints::new(400.0),
                PdfColor::BEIGE,
                PdfPoints::new(1.0),
            )
            .unwrap();

        let raw_points: Vec<(PdfPoints, PdfPoints)> = object
            .as_path_object()
            .unwrap()
            .segments()
            .iter()
            .map(|segment| segment.point())
            .collect();

        let delta_x = PdfPoints::new(50.0);
        let delta_y = PdfPoints::new(-25.0);

        let matrix = PdfMatrix::identity().translate(delta_x, delta_y).unwrap();

        let transformed_points: Vec<(PdfPoints, PdfPoints)> = object
            .as_path_object()
            .unwrap()
            .segments()
            .transform(matrix)
            .iter()
            .map(|segment| segment.point())
            .collect();

        for (raw, transformed) in raw_points.iter().zip(transformed_points) {
            assert_eq!(transformed.0, raw.0 + delta_x);
            assert_eq!(transformed.1, raw.1 + delta_y);
        }
    }
}
