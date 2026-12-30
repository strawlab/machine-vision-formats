//! Implementation of an image type which owns its own image buffer

#[cfg(not(feature = "std"))]
use alloc::boxed::Box;
#[cfg(not(feature = "std"))]
use alloc::vec;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use crate::{
    ImageBuffer, ImageBufferMutRef, ImageBufferRef, ImageData, ImageMutData, OwnedImageStride,
    PixelFormat, Stride,
};

// -----

/// An owned image buffer with strided pixel format `FMT`.
#[derive(Clone)]
pub struct OImage<FMT: PixelFormat> {
    buf: Vec<u8>,
    width: u32,
    height: u32,
    stride: usize,
    fmt: std::marker::PhantomData<FMT>,
}

impl<FMT: PixelFormat> ImageData<FMT> for OImage<FMT> {
    fn width(&self) -> u32 {
        self.width
    }
    fn height(&self) -> u32 {
        self.height
    }
    fn buffer_ref(&self) -> ImageBufferRef<'_, FMT> {
        ImageBufferRef::new(&self.buf)
    }
    fn buffer(self) -> ImageBuffer<FMT> {
        // move the data
        ImageBuffer {
            data: self.buf,
            pixel_format: self.fmt,
        }
    }
}

impl<FMT: PixelFormat> ImageMutData<FMT> for OImage<FMT> {
    fn buffer_mut_ref(&mut self) -> ImageBufferMutRef<'_, FMT> {
        ImageBufferMutRef::new(&mut self.buf)
    }
}

impl<FMT: PixelFormat> Stride for OImage<FMT> {
    fn stride(&self) -> usize {
        self.stride
    }
}

impl<FMT: PixelFormat> OImage<FMT> {
    /// Move a `Vec<u8>` buffer as the backing store for an ImageStruct for
    /// image.
    ///
    /// Returns None if the buffer is not large enough to store an image of the
    /// desired properties, if the size overflows, or if `stride` is smaller than a row.
    pub fn new(width: u32, height: u32, stride: usize, buf: Vec<u8>) -> Option<Self> {
        let fmt = crate::pixel_format::pixfmt::<FMT>().unwrap();
        if buf.len() < fmt.min_buffer_len(width, height, stride)? {
            return None;
        }
        Some(Self {
            width,
            height,
            stride,
            buf,
            fmt: std::marker::PhantomData,
        })
    }

    /// Allocate minimum size buffer for image and fill with zeros
    ///
    /// Returns None if the size overflows or `stride` is smaller than a row.
    pub fn zeros(width: u32, height: u32, stride: usize) -> Option<Self> {
        let fmt = crate::pixel_format::pixfmt::<FMT>().unwrap();
        let sz = fmt.min_buffer_len(width, height, stride)?;
        let buf = vec![0u8; sz];
        Some(Self {
            width,
            height,
            stride,
            buf,
            fmt: std::marker::PhantomData,
        })
    }

    /// Move the source buffer into an owned image, preserving its stride.
    ///
    /// # Panics
    ///
    /// Panics if [`Self::new`] rejects the source layout or buffer, or if the
    /// pixel format is unknown.
    pub fn from_owned(orig: impl OwnedImageStride<FMT>) -> Self {
        let width = orig.width();
        let height = orig.height();
        let stride = orig.stride();
        let buf: Vec<u8> = orig.into(); // move data
        Self::new(width, height, stride, buf).expect("source image has an invalid layout")
    }
}

/// Compile-time test to ensure ImageStruct implements Send.
fn _test_owned_image_implements_send<F: PixelFormat + Send>() {
    fn implements<T: Send>() {}
    implements::<OImage<F>>();
}

/// Compile-time test to ensure ImageStruct implements Stride.
fn _test_owned_image_implements_stride<F: PixelFormat>() {
    fn implements<T: Stride, F>() {}
    implements::<OImage<F>, F>();
}

/// Compile-time test to ensure ImageStruct implements Into<Vec<u8>>.
fn _test_owned_image_implements_into_vec_u8<F: PixelFormat>() {
    fn implements<T: Into<Vec<u8>>>() {}
    implements::<OImage<F>>();
}

impl<F: PixelFormat> std::fmt::Debug for OImage<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ImageStruct")
            .field("fmt", &self.fmt)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("stride", &self.stride)
            .finish_non_exhaustive()
    }
}

impl<F: PixelFormat> OImage<F> {
    /// Copy the entire source buffer, including any padding, preserving its stride.
    ///
    /// # Panics
    ///
    /// Panics if [`Self::new`] rejects the source layout or buffer, or if the
    /// pixel format is unknown.
    pub fn copy_from<FRAME: crate::ImageStride<F>>(frame: &FRAME) -> OImage<F> {
        let width = frame.width();
        let height = frame.height();
        let stride = frame.stride();
        let buf = frame.image_data().to_vec(); // copy data

        Self::new(width, height, stride, buf).expect("source image has an invalid layout")
    }
}

impl<F: PixelFormat> From<OImage<F>> for Vec<u8> {
    fn from(orig: OImage<F>) -> Vec<u8> {
        orig.buf
    }
}

impl<F: PixelFormat> From<Box<OImage<F>>> for Vec<u8> {
    fn from(orig: Box<OImage<F>>) -> Vec<u8> {
        orig.buf
    }
}

#[test]
fn test_alloc() {
    // test the key size of 0 and some other arbitrary size.
    for width in [0, 640] {
        for height in [0, 480] {
            let min_stride = (width * 3) as usize; // RGB8 has 3 bytes per pixel
            for stride in [min_stride, min_stride + 10] {
                // Test zeros.
                let img =
                    OImage::<crate::pixel_format::RGB8>::zeros(width, height, stride).unwrap();
                assert_eq!(img.width(), width);
                assert_eq!(img.height(), height);
                assert_eq!(img.stride(), stride);

                // Test new.
                let sz = height as usize * stride;
                let buf = vec![0u8; sz]; // allocate buffer
                let img =
                    OImage::<crate::pixel_format::RGB8>::new(width, height, stride, buf).unwrap();
                assert_eq!(img.width(), width);
                assert_eq!(img.height(), height);
                assert_eq!(img.stride(), stride);
            }
        }
    }
}

#[test]
fn test_buffer_size() {
    use crate::{iter::HasRowChunksExact, pixel_format::RGB8};

    // RGB8 has 3 bytes per pixel, so a row of 3 pixels is 9 bytes.
    const WIDTH: u32 = 3;
    const HEIGHT: u32 = 2;
    const STRIDE: usize = 12;
    // The image ends at its last pixel, before the padding of the last row.
    const MIN_LEN: usize = STRIDE + 9;

    assert!(OImage::<RGB8>::new(WIDTH, HEIGHT, STRIDE, vec![0u8; MIN_LEN - 1]).is_none());
    for len in [MIN_LEN, STRIDE * HEIGHT as usize] {
        let im = OImage::<RGB8>::new(WIDTH, HEIGHT, STRIDE, vec![0u8; len]).unwrap();
        assert_eq!(im.image_data().len(), len);
        assert!(im.rowchunks_exact().map(|row| row.len()).eq([9, 9]));
    }

    // `zeros` allocates no padding for the last row.
    let im = OImage::<RGB8>::zeros(WIDTH, HEIGHT, STRIDE).unwrap();
    assert_eq!(im.image_data().len(), MIN_LEN);
    assert!(im.rowchunks_exact().map(|row| row.len()).eq([9, 9]));
}

#[test]
#[expect(deprecated, reason = "NV12 must keep working for hardware encoders")]
fn test_stride_smaller_than_a_row() {
    use crate::pixel_format::{Mono8, NV12, RGB8};

    // Rows of 9 bytes would overlap with a stride of 8.
    assert!(OImage::<RGB8>::new(3, 2, 8, vec![0u8; 100]).is_none());
    assert!(OImage::<RGB8>::zeros(3, 2, 8).is_none());
    assert!(OImage::<RGB8>::new(3, 2, 9, vec![0u8; 100]).is_some());
    assert!(OImage::<RGB8>::zeros(3, 2, 9).is_some());
    // A single row has no following row, but its stride is checked alike.
    assert!(OImage::<Mono8>::new(10, 1, 5, vec![0u8; 100]).is_none());
    // So is that of an image without rows.
    assert!(OImage::<RGB8>::zeros(3, 0, 8).is_none());
    assert!(OImage::<RGB8>::zeros(3, 0, 9).is_some());

    // NV12 is planar. A row of its luma plane has one byte per pixel.
    assert!(OImage::<NV12>::new(4, 2, 3, vec![0u8; 100]).is_none());
    assert!(OImage::<NV12>::new(4, 2, 4, vec![0u8; 100]).is_some());
}

#[test]
fn reject_impossible_buffer_sizes() {
    use crate::{
        image_ref::{ImageRef, ImageRefMut},
        pixel_format::Mono8,
    };

    // Addition overflow, multiplication overflow, and an unrepresentable slice.
    for (height, stride) in [
        (2, usize::MAX),
        (3, usize::MAX / 2 + 1),
        (2, isize::MAX as usize),
    ] {
        assert!(ImageRef::<Mono8>::new(1, height, stride, &[]).is_none());
        assert!(ImageRefMut::<Mono8>::new(1, height, stride, &mut []).is_none());
        assert!(OImage::<Mono8>::new(1, height, stride, vec![]).is_none());
        assert!(OImage::<Mono8>::zeros(1, height, stride).is_none());
    }
    // A wide row may fit in bytes even when its bit count overflows usize.
    assert_eq!(crate::PixFmt::RGB8.row_bytes(1 << 29), Some(3 << 29));
    assert_eq!(
        crate::PixFmt::RGBA8.row_bytes(u32::MAX),
        usize::try_from(4 * u64::from(u32::MAX)).ok()
    );
}

#[test]
#[should_panic(expected = "source image has an invalid layout")]
fn copy_from_rejects_short_stride() {
    // Simulate an external ImageStride with enough bytes but overlapping rows.
    let mut source = OImage::<crate::pixel_format::Mono8>::zeros(3, 2, 3).unwrap();
    source.stride = 2;
    OImage::copy_from(&source);
}

#[test]
#[should_panic(expected = "source image has an invalid layout")]
fn copy_from_rejects_short_buffer() {
    let mut source = OImage::<crate::pixel_format::Mono8>::zeros(3, 2, 4).unwrap();
    source.buf.pop();
    OImage::copy_from(&source);
}

#[test]
fn copy_from_preserves_padding_and_pixels() {
    use crate::{image_ref::ImageRef, pixel_format::Mono8};

    let data = [1, 2, 3, 0, 4, 5, 6];
    let source = ImageRef::<Mono8>::new(3, 2, 4, &data).unwrap();
    let copy = OImage::copy_from(&source);
    assert_eq!((copy.width(), copy.height(), copy.stride()), (3, 2, 4));
    assert_eq!(copy.image_data(), &data);
}
