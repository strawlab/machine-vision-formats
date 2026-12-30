//! References to image data

use crate::{ImageBufferMutRef, ImageBufferRef, ImageData, ImageMutData, PixelFormat, Stride};

// -----

/// A view of image to have pixel format `FMT`.
pub struct ImageRef<'a, FMT: PixelFormat> {
    buf: &'a [u8],
    width: u32,
    height: u32,
    stride: usize,
    fmt: std::marker::PhantomData<FMT>,
}

impl<'a, FMT: PixelFormat> ImageRef<'a, FMT> {
    /// Use a `&[u8]` slice as the backing store for an ImageRef.
    ///
    /// Returns None if the buffer is not large enough to store an image of the
    /// desired properties, or if `stride` is smaller than a row of the image.
    pub fn new(width: u32, height: u32, stride: usize, buf: &'a [u8]) -> Option<Self> {
        let fmt = crate::pixel_format::pixfmt::<FMT>().unwrap();
        let min_stride = fmt.bits_per_pixel() as usize * width as usize / 8;

        if stride < fmt.min_stride(width) {
            return None;
        }
        if height > 0 {
            // Check buffer size. (With height==0, we accept zero length
            // buffer.)
            let sz = stride * (height as usize - 1) + min_stride;
            if buf.len() < sz {
                return None;
            }
        }
        Some(Self {
            width,
            height,
            stride,
            buf,
            fmt: std::marker::PhantomData,
        })
    }
}

impl<F: PixelFormat> std::fmt::Debug for ImageRef<'_, F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ImageRef")
            .field("fmt", &self.fmt)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("stride", &self.stride)
            .finish_non_exhaustive()
    }
}

impl<FMT: PixelFormat> ImageData<FMT> for ImageRef<'_, FMT> {
    fn width(&self) -> u32 {
        self.width
    }
    fn height(&self) -> u32 {
        self.height
    }
    fn buffer_ref(&self) -> ImageBufferRef<'_, FMT> {
        ImageBufferRef::new(self.buf)
    }
    #[cfg(any(feature = "std", feature = "alloc"))]
    fn buffer(self) -> crate::ImageBuffer<FMT> {
        // copy the data
        self.buffer_ref().to_buffer()
    }
}

impl<FMT: PixelFormat> Stride for ImageRef<'_, FMT> {
    fn stride(&self) -> usize {
        self.stride
    }
}

// -----

/// A view of mutable image to have pixel format `FMT`.
pub struct ImageRefMut<'a, FMT: PixelFormat> {
    buf: &'a mut [u8],
    width: u32,
    height: u32,
    stride: usize,
    fmt: std::marker::PhantomData<FMT>,
}

impl<'a, FMT: PixelFormat> ImageRefMut<'a, FMT> {
    /// Use a `&mut [u8]` slice as the backing store for an ImageRefMut.
    ///
    /// Returns None if the buffer is not large enough to store an image of the
    /// desired properties, or if `stride` is smaller than a row of the image.
    pub fn new(width: u32, height: u32, stride: usize, buf: &'a mut [u8]) -> Option<Self> {
        let fmt = crate::pixel_format::pixfmt::<FMT>().unwrap();
        let min_stride = fmt.bits_per_pixel() as usize * width as usize / 8;

        if stride < fmt.min_stride(width) {
            return None;
        }
        if height > 0 {
            // Check buffer size. (With height==0, we accept zero length
            // buffer.)
            let sz = stride * (height as usize - 1) + min_stride;
            if buf.len() < sz {
                return None;
            }
        }
        Some(Self {
            width,
            height,
            stride,
            buf,
            fmt: std::marker::PhantomData,
        })
    }
}

impl<F: PixelFormat> std::fmt::Debug for ImageRefMut<'_, F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ImageRefMut")
            .field("fmt", &self.fmt)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("stride", &self.stride)
            .finish_non_exhaustive()
    }
}

impl<FMT: PixelFormat> ImageData<FMT> for ImageRefMut<'_, FMT> {
    fn width(&self) -> u32 {
        self.width
    }
    fn height(&self) -> u32 {
        self.height
    }
    fn buffer_ref(&self) -> ImageBufferRef<'_, FMT> {
        ImageBufferRef::new(self.buf)
    }
    #[cfg(any(feature = "std", feature = "alloc"))]
    fn buffer(self) -> crate::ImageBuffer<FMT> {
        // copy the data
        self.buffer_ref().to_buffer()
    }
}

impl<FMT: PixelFormat> ImageMutData<FMT> for ImageRefMut<'_, FMT> {
    fn buffer_mut_ref(&mut self) -> ImageBufferMutRef<'_, FMT> {
        ImageBufferMutRef::new(self.buf)
    }
}

impl<FMT: PixelFormat> Stride for ImageRefMut<'_, FMT> {
    fn stride(&self) -> usize {
        self.stride
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{iter::HasRowChunksExact, pixel_format::RGB8};

    // RGB8 has 3 bytes per pixel, so a row of 3 pixels is 9 bytes.
    const WIDTH: u32 = 3;
    const HEIGHT: u32 = 2;
    const STRIDE: usize = 12;
    /// The image ends at its last pixel, before the padding of the last row.
    const MIN_LEN: usize = STRIDE + 9;

    #[test]
    fn image_ref_checks_the_buffer_size() {
        let buf = [0u8; STRIDE * HEIGHT as usize];
        assert!(ImageRef::<RGB8>::new(WIDTH, HEIGHT, STRIDE, &buf[..MIN_LEN - 1]).is_none());
        for len in [MIN_LEN, buf.len()] {
            let im = ImageRef::<RGB8>::new(WIDTH, HEIGHT, STRIDE, &buf[..len]).unwrap();
            assert_eq!(
                (im.width(), im.height(), im.stride()),
                (WIDTH, HEIGHT, STRIDE)
            );
            assert_eq!(im.image_data().len(), len);
            assert!(im.rowchunks_exact().map(|row| row.len()).eq([9, 9]));
        }
    }

    #[test]
    fn image_ref_mut_checks_the_buffer_size() {
        let mut buf = [0u8; STRIDE * HEIGHT as usize];
        assert!(ImageRefMut::<RGB8>::new(WIDTH, HEIGHT, STRIDE, &mut buf[..MIN_LEN - 1]).is_none());
        for len in [MIN_LEN, buf.len()] {
            let im = ImageRefMut::<RGB8>::new(WIDTH, HEIGHT, STRIDE, &mut buf[..len]).unwrap();
            assert_eq!(
                (im.width(), im.height(), im.stride()),
                (WIDTH, HEIGHT, STRIDE)
            );
            assert_eq!(im.image_data().len(), len);
            assert!(im.rowchunks_exact().map(|row| row.len()).eq([9, 9]));
        }
    }

    #[test]
    #[expect(deprecated, reason = "NV12 must keep working for hardware encoders")]
    fn a_stride_smaller_than_a_row_is_refused() {
        use crate::pixel_format::{Mono8, NV12};

        let mut buf = [0u8; 100];

        // Rows of 9 bytes would overlap with a stride of 8.
        assert!(ImageRef::<RGB8>::new(WIDTH, HEIGHT, 8, &buf).is_none());
        assert!(ImageRef::<RGB8>::new(WIDTH, HEIGHT, 9, &buf).is_some());
        assert!(ImageRefMut::<RGB8>::new(WIDTH, HEIGHT, 8, &mut buf).is_none());
        assert!(ImageRefMut::<RGB8>::new(WIDTH, HEIGHT, 9, &mut buf).is_some());
        // A single row has no following row, but its stride is checked alike.
        assert!(ImageRef::<Mono8>::new(10, 1, 5, &buf).is_none());
        assert!(ImageRefMut::<Mono8>::new(10, 1, 5, &mut buf).is_none());

        // NV12 is planar. A row of its luma plane has one byte per pixel.
        assert!(ImageRef::<NV12>::new(4, 2, 3, &buf).is_none());
        assert!(ImageRef::<NV12>::new(4, 2, 4, &buf).is_some());
        assert!(ImageRefMut::<NV12>::new(4, 2, 3, &mut buf).is_none());
        assert!(ImageRefMut::<NV12>::new(4, 2, 4, &mut buf).is_some());
    }

    #[test]
    fn an_image_without_rows_is_accepted() {
        // As `OImage`. A buffer of any length will do, also an empty one.
        let mut buf = [0u8; STRIDE];
        for len in [0, STRIDE] {
            let im = ImageRef::<RGB8>::new(WIDTH, 0, STRIDE, &buf[..len]).unwrap();
            assert_eq!((im.width(), im.height(), im.stride()), (WIDTH, 0, STRIDE));
            assert_eq!(im.rowchunks_exact().count(), 0);

            let im = ImageRefMut::<RGB8>::new(WIDTH, 0, STRIDE, &mut buf[..len]).unwrap();
            assert_eq!((im.width(), im.height(), im.stride()), (WIDTH, 0, STRIDE));
            assert_eq!(im.rowchunks_exact().count(), 0);
        }
        // An image without pixels at all.
        assert!(ImageRef::<RGB8>::new(0, 0, 0, &[]).is_some());
        assert!(ImageRefMut::<RGB8>::new(0, 0, 0, &mut []).is_some());
        // The stride is checked as for an image with rows.
        assert!(ImageRef::<RGB8>::new(WIDTH, 0, 8, &[]).is_none());
        assert!(ImageRefMut::<RGB8>::new(WIDTH, 0, 8, &mut []).is_none());
    }
}
