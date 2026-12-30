//! Types to facilitate iterating over images

use crate::{ImageMutStride, ImageStride, PixelFormat, pixel_format};

/// An image whose rows can be iterated over.
// In a semver-breaking change, we could eliminate this trait and make its
// method part of ImageStride.
pub trait HasRowChunksExact<F>: ImageStride<F> {
    fn rowchunks_exact(&self) -> RowChunksExact<'_>;
}

impl<S, F> HasRowChunksExact<F> for S
where
    S: ImageStride<F>,
    F: PixelFormat,
{
    fn rowchunks_exact(&self) -> RowChunksExact<'_> {
        let fmt = pixel_format::pixfmt::<F>().unwrap();
        let valid_stride = fmt.row_bytes(self.width()).expect("row size overflow");

        let stride = self.stride();
        let height = self.height() as usize;
        let buf = self.buffer_ref().data;

        RowChunksExact {
            height,
            buf,
            stride,
            valid_stride,
        }
    }
}

pub struct RowChunksExact<'a> {
    height: usize,
    buf: &'a [u8],
    stride: usize,
    valid_stride: usize,
}

impl std::fmt::Debug for RowChunksExact<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RowChunksExact")
            .field("stride", &self.stride)
            .field("valid_stride", &self.valid_stride)
            .finish_non_exhaustive()
    }
}

impl<'a> Iterator for RowChunksExact<'a> {
    type Item = &'a [u8];

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.height == 0 {
            return None;
        }
        self.height -= 1;
        // The last row may end before its padding.
        let (row, rest) = self.buf.split_at(self.stride.min(self.buf.len()));
        self.buf = rest;
        Some(&row[..self.valid_stride])
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.height, Some(self.height))
    }
}

impl ExactSizeIterator for RowChunksExact<'_> {}

impl std::iter::FusedIterator for RowChunksExact<'_> {}

impl<'a> DoubleEndedIterator for RowChunksExact<'a> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.height == 0 {
            return None;
        }
        self.height -= 1;
        // self.buf begins with first row. We want to return the last row, which
        // may be partial.
        let (rest, row) = self.buf.split_at(
            self.height
                .checked_mul(self.stride)
                .expect("row offset overflow"),
        );
        self.buf = rest;
        Some(&row[..self.valid_stride])
    }
}

/// An image whose mutable rows can be iterated over.
// In a semver-breaking change, we could eliminate this trait and make its
// method part of ImageMutStride.
pub trait HasRowChunksExactMut<F>: ImageMutStride<F> {
    fn rowchunks_exact_mut(&mut self) -> RowChunksExactMut<'_>;
}
impl<S, F> HasRowChunksExactMut<F> for S
where
    S: ImageMutStride<F>,
    F: PixelFormat,
{
    fn rowchunks_exact_mut(&mut self) -> RowChunksExactMut<'_> {
        let fmt = pixel_format::pixfmt::<F>().unwrap();
        let valid_stride = fmt.row_bytes(self.width()).expect("row size overflow");

        let stride = self.stride();
        let height = self.height() as usize;
        let buf = self.buffer_mut_ref().data;
        RowChunksExactMut {
            height,
            buf,
            stride,
            valid_stride,
        }
    }
}

pub struct RowChunksExactMut<'a> {
    height: usize,
    buf: &'a mut [u8],
    stride: usize,
    valid_stride: usize,
}

impl std::fmt::Debug for RowChunksExactMut<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RowChunksExactMut")
            .field("stride", &self.stride)
            .field("valid_stride", &self.valid_stride)
            .finish_non_exhaustive()
    }
}

impl<'a> Iterator for RowChunksExactMut<'a> {
    type Item = &'a mut [u8];

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.height == 0 {
            return None;
        }
        self.height -= 1;
        let buf = std::mem::take(&mut self.buf);
        // The last row may end before its padding.
        let (row, rest) = buf.split_at_mut(self.stride.min(buf.len()));
        self.buf = rest;
        Some(&mut row[..self.valid_stride])
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.height, Some(self.height))
    }
}

impl ExactSizeIterator for RowChunksExactMut<'_> {}

impl std::iter::FusedIterator for RowChunksExactMut<'_> {}

impl<'a> DoubleEndedIterator for RowChunksExactMut<'a> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.height == 0 {
            return None;
        }
        self.height -= 1;
        // self.buf begins with first row. We want to return the last row, which
        // may be partial.
        let buf = std::mem::take(&mut self.buf);
        let (rest, row) = buf.split_at_mut(
            self.height
                .checked_mul(self.stride)
                .expect("row offset overflow"),
        );
        self.buf = rest;
        Some(&mut row[..self.valid_stride])
    }
}

#[cfg(test)]
mod test {
    use crate::{
        ImageBuffer, ImageBufferMutRef, ImageBufferRef, ImageData, ImageMutData, Stride,
        iter::{HasRowChunksExact, HasRowChunksExactMut},
        pixel_format::Mono8,
    };

    struct RoiIm<'a> {
        width: u32,
        height: u32,
        stride: usize,
        buf: &'a [u8],
    }

    impl Stride for RoiIm<'_> {
        fn stride(&self) -> usize {
            self.stride
        }
    }

    impl ImageData<Mono8> for RoiIm<'_> {
        fn width(&self) -> u32 {
            self.width
        }
        fn height(&self) -> u32 {
            self.height
        }
        fn buffer_ref(&self) -> ImageBufferRef<'_, Mono8> {
            ImageBufferRef {
                data: self.buf,
                pixel_format: std::marker::PhantomData,
            }
        }
        fn buffer(self) -> ImageBuffer<Mono8> {
            // copy the data
            self.buffer_ref().to_buffer()
        }
    }

    struct RoiImMut<'a> {
        width: u32,
        height: u32,
        stride: usize,
        buf: &'a mut [u8],
    }

    impl Stride for RoiImMut<'_> {
        fn stride(&self) -> usize {
            self.stride
        }
    }

    impl ImageData<Mono8> for RoiImMut<'_> {
        fn width(&self) -> u32 {
            self.width
        }
        fn height(&self) -> u32 {
            self.height
        }
        fn buffer_ref(&self) -> ImageBufferRef<'_, Mono8> {
            ImageBufferRef {
                data: self.buf,
                pixel_format: std::marker::PhantomData,
            }
        }
        fn buffer(self) -> ImageBuffer<Mono8> {
            // copy the data
            self.buffer_ref().to_buffer()
        }
    }

    impl ImageMutData<Mono8> for RoiImMut<'_> {
        fn buffer_mut_ref(&mut self) -> ImageBufferMutRef<'_, Mono8> {
            ImageBufferMutRef {
                data: self.buf,
                pixel_format: std::marker::PhantomData,
            }
        }
    }

    #[test]
    fn test_roi_at_start() {
        const STRIDE: usize = 10;
        const ORIG_W: usize = 10;
        const ORIG_H: usize = 10;
        let mut image_data = [0u8; STRIDE * ORIG_H];

        // fill with useful pattern
        for row in 0..ORIG_H {
            for col in 0..ORIG_W {
                image_data[row * STRIDE + col] = (row * 10_usize + col) as u8;
            }
        }

        // generate an ROI
        let width = 2;
        let height = 2;
        let (row, col) = (2, 2);

        // create image of this ROI
        let im = RoiIm {
            width,
            height,
            stride: STRIDE,
            buf: &image_data[(row * STRIDE + col)..],
        };

        let mut rowchunk_iter = im.rowchunks_exact();
        assert_eq!(rowchunk_iter.next(), Some(&[22, 23][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[32, 33][..]));
        assert_eq!(rowchunk_iter.next(), None);
    }

    #[test]
    fn test_roi_at_end() {
        const STRIDE: usize = 10;
        const ORIG_W: usize = 10;
        const ORIG_H: usize = 10;
        let mut image_data = [0u8; STRIDE * ORIG_H];

        // fill with useful pattern
        for row in 0..ORIG_H {
            for col in 0..ORIG_W {
                image_data[row * STRIDE + col] = (row * 10_usize + col) as u8;
            }
        }

        // generate an ROI
        let width = 3;
        let height = 4;
        let (row, col) = (6, 7);

        // create image of this ROI
        let im = RoiIm {
            width,
            height,
            stride: STRIDE,
            buf: &image_data[(row * STRIDE + col)..],
        };

        let mut rowchunk_iter = im.rowchunks_exact();
        assert_eq!(rowchunk_iter.next(), Some(&[67, 68, 69][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[77, 78, 79][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[87, 88, 89][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[97, 98, 99][..]));
        assert_eq!(rowchunk_iter.next(), None);
    }

    #[test]
    fn test_mut_roi_at_start() {
        const STRIDE: usize = 10;
        const ORIG_W: usize = 10;
        const ORIG_H: usize = 10;
        let mut image_data = [0u8; STRIDE * ORIG_H];

        // fill with useful pattern
        for row in 0..ORIG_H {
            for col in 0..ORIG_W {
                image_data[row * STRIDE + col] = (row * 10_usize + col) as u8;
            }
        }

        // generate an ROI
        let width = 2;
        let height = 2;
        let (row, col) = (2, 2);

        {
            // create mutable image of this ROI
            let mut im = RoiImMut {
                width,
                height,
                stride: STRIDE,
                buf: &mut image_data[(row * STRIDE + col)..],
            };

            let mut rowchunk_iter = im.rowchunks_exact_mut();
            let mut row2 = rowchunk_iter.next();
            assert_eq!(row2, Some(&mut [22, 23][..]));
            row2.as_mut().unwrap()[0] += 100;
            row2.as_mut().unwrap()[1] += 100;
            let mut row3 = rowchunk_iter.next();
            assert_eq!(row3, Some(&mut [32, 33][..]));
            row3.as_mut().unwrap()[0] += 100;
            row3.as_mut().unwrap()[1] += 100;
            assert_eq!(rowchunk_iter.next(), None);
        }

        // create image of this ROI
        let im = RoiIm {
            width,
            height,
            stride: STRIDE,
            buf: &image_data[(row * STRIDE + col)..],
        };

        let mut rowchunk_iter = im.rowchunks_exact();
        assert_eq!(rowchunk_iter.next(), Some(&[122, 123][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[132, 133][..]));
        assert_eq!(rowchunk_iter.next(), None);
    }

    #[test]
    fn test_mut_roi_at_end() {
        const STRIDE: usize = 10;
        const ORIG_W: usize = 10;
        const ORIG_H: usize = 10;
        let mut image_data = [0u8; STRIDE * ORIG_H];

        // fill with useful pattern
        for row in 0..ORIG_H {
            for col in 0..ORIG_W {
                image_data[row * STRIDE + col] = (row * 10_usize + col) as u8;
            }
        }

        // generate an ROI
        let width = 3;
        let height = 4;
        let (row, col) = (6, 7);

        {
            // create mutable image of this ROI
            let mut im = RoiImMut {
                width,
                height,
                stride: STRIDE,
                buf: &mut image_data[(row * STRIDE + col)..],
            };

            let mut rowchunk_iter = im.rowchunks_exact_mut();
            for row_num in row..(row + height as usize) {
                let mut this_row = rowchunk_iter.next();
                assert_eq!(
                    this_row,
                    Some(
                        &mut [
                            row_num as u8 * 10 + col as u8,
                            row_num as u8 * 10 + col as u8 + 1,
                            row_num as u8 * 10 + col as u8 + 2
                        ][..]
                    )
                );
                for col in 0..width as usize {
                    this_row.as_mut().unwrap()[col] += 100;
                }
            }
            assert_eq!(rowchunk_iter.next(), None);
        }

        // create image of this ROI
        let im = RoiIm {
            width,
            height,
            stride: STRIDE,
            buf: &image_data[(row * STRIDE + col)..],
        };

        let mut rowchunk_iter = im.rowchunks_exact();
        assert_eq!(rowchunk_iter.next(), Some(&[167, 168, 169][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[177, 178, 179][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[187, 188, 189][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[197, 198, 199][..]));
        assert_eq!(rowchunk_iter.next(), None);
    }

    #[test]
    fn test_mut_roi_reverse_iterator() {
        const STRIDE: usize = 10;
        const ORIG_W: usize = 10;
        const ORIG_H: usize = 10;
        let mut image_data = [0u8; STRIDE * ORIG_H];

        // fill with useful pattern
        for row in 0..ORIG_H {
            for col in 0..ORIG_W {
                image_data[row * STRIDE + col] = (row * 10_usize + col) as u8;
            }
        }

        // generate an ROI
        let width = 2;
        let height = 4;
        let (row, col) = (2, 2);

        {
            // create mutable image of this ROI
            let mut im = RoiImMut {
                width,
                height,
                stride: STRIDE,
                buf: &mut image_data[(row * STRIDE + col)..],
            };

            // test length of backwards iterator
            {
                let mut rowchunk_iter = im.rowchunks_exact_mut();
                assert!(rowchunk_iter.next_back().is_some());
                assert!(rowchunk_iter.next_back().is_some());
                assert!(rowchunk_iter.next_back().is_some());
                assert!(rowchunk_iter.next_back().is_some());
                assert!(rowchunk_iter.next_back().is_none());
            }

            // test interleaved forward and backward iteration
            {
                let mut rowchunk_iter = im.rowchunks_exact_mut();
                let mut row5 = rowchunk_iter.next_back();
                assert_eq!(row5, Some(&mut [52, 53][..]));
                row5.as_mut().unwrap()[0] += 100;
                row5.as_mut().unwrap()[1] += 100;
                let mut row2 = rowchunk_iter.next();
                assert_eq!(row2, Some(&mut [22, 23][..]));
                row2.as_mut().unwrap()[0] += 100;
                row2.as_mut().unwrap()[1] += 100;

                let mut row4 = rowchunk_iter.next_back();
                assert_eq!(row4, Some(&mut [42, 43][..]));
                row4.as_mut().unwrap()[0] += 100;
                row4.as_mut().unwrap()[1] += 100;

                let mut row3 = rowchunk_iter.next();
                assert_eq!(row3, Some(&mut [32, 33][..]));
                row3.as_mut().unwrap()[0] += 100;
                row3.as_mut().unwrap()[1] += 100;

                assert_eq!(rowchunk_iter.next_back(), None);
            }
        }

        // create image of this ROI
        let im = RoiIm {
            width,
            height,
            stride: STRIDE,
            buf: &image_data[(row * STRIDE + col)..],
        };

        let mut rowchunk_iter = im.rowchunks_exact();
        assert_eq!(rowchunk_iter.next(), Some(&[122, 123][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[132, 133][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[142, 143][..]));
        assert_eq!(rowchunk_iter.next(), Some(&[152, 153][..]));
        assert_eq!(rowchunk_iter.next(), None);
    }

    #[test]
    fn test_roi_reverse_iterator() {
        const STRIDE: usize = 10;
        const ORIG_W: usize = 10;
        const ORIG_H: usize = 10;
        let mut image_data = [0u8; STRIDE * ORIG_H];

        // fill with useful pattern
        for row in 0..ORIG_H {
            for col in 0..ORIG_W {
                image_data[row * STRIDE + col] = (row * 10_usize + col) as u8;
            }
        }

        // generate an ROI
        let width = 2;
        let height = 4;
        let (row, col) = (2, 2);

        {
            // create image of this ROI
            let im = RoiIm {
                width,
                height,
                stride: STRIDE,
                buf: &image_data[(row * STRIDE + col)..],
            };

            // test length of backwards iterator
            {
                let mut rowchunk_iter = im.rowchunks_exact();
                assert!(rowchunk_iter.next_back().is_some());
                assert!(rowchunk_iter.next_back().is_some());
                assert!(rowchunk_iter.next_back().is_some());
                assert!(rowchunk_iter.next_back().is_some());
                assert!(rowchunk_iter.next_back().is_none());
            }

            // test interleaved forward and backward iteration
            {
                let mut rowchunk_iter = im.rowchunks_exact();
                let row5 = rowchunk_iter.next_back();
                assert_eq!(row5, Some(&[52, 53][..]));
                let row2 = rowchunk_iter.next();
                assert_eq!(row2, Some(&[22, 23][..]));
                let row4 = rowchunk_iter.next_back();
                assert_eq!(row4, Some(&[42, 43][..]));
                let row3 = rowchunk_iter.next();
                assert_eq!(row3, Some(&[32, 33][..]));
                assert_eq!(rowchunk_iter.next_back(), None);
            }
        }
    }

    #[test]
    fn test_len() {
        const STRIDE: usize = 10;
        const W: u32 = 8;
        const H: u32 = 3;
        // The buffer ends at the last pixel, before the padding of the last row.
        let mut image_data = [0u8; STRIDE * 2 + W as usize];

        {
            let im = RoiIm {
                width: W,
                height: H,
                stride: STRIDE,
                buf: &image_data,
            };
            let mut rowchunk_iter = im.rowchunks_exact();
            assert_eq!(rowchunk_iter.len(), 3);
            assert_eq!(rowchunk_iter.size_hint(), (3, Some(3)));
            assert!(rowchunk_iter.next().is_some());
            assert_eq!(rowchunk_iter.len(), 2);
            assert!(rowchunk_iter.next_back().is_some());
            assert_eq!(rowchunk_iter.len(), 1);
            assert!(rowchunk_iter.next().is_some());
            assert_eq!(rowchunk_iter.len(), 0);
            // The iterator is fused: it stays at its end.
            assert!(rowchunk_iter.next().is_none());
            assert!(rowchunk_iter.next_back().is_none());
            assert!(rowchunk_iter.next().is_none());
            assert_eq!(rowchunk_iter.len(), 0);
        }

        {
            let mut im = RoiImMut {
                width: W,
                height: H,
                stride: STRIDE,
                buf: &mut image_data,
            };
            let mut rowchunk_iter = im.rowchunks_exact_mut();
            assert_eq!(rowchunk_iter.len(), 3);
            assert_eq!(rowchunk_iter.size_hint(), (3, Some(3)));
            assert!(rowchunk_iter.next().is_some());
            assert_eq!(rowchunk_iter.len(), 2);
            assert!(rowchunk_iter.next_back().is_some());
            assert_eq!(rowchunk_iter.len(), 1);
            assert!(rowchunk_iter.next().is_some());
            assert_eq!(rowchunk_iter.len(), 0);
            assert!(rowchunk_iter.next().is_none());
            assert!(rowchunk_iter.next_back().is_none());
            assert!(rowchunk_iter.next().is_none());
            assert_eq!(rowchunk_iter.len(), 0);
        }
    }
}
