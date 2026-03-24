const SIDE_U8: u8 = 32;
const SIDE_U16: u16 = SIDE_U8 as u16;
const SIDE_POW2_U16: u16 = SIDE_U16 * SIDE_U16;
const SIDE_POW3_U16: u16 = SIDE_POW2_U16 * SIDE_U16;

#[derive(Debug, Copy, Clone)]
pub struct Index3([u8; 3]);

impl Index3 {
    #[inline]
    pub fn new(indices: [u8; 3]) -> Option<Self> {
        if indices.iter().copied().all(|i| i < SIDE_U8) {
            Some(Self(indices))
        } else {
            None
        }
    }

    #[inline]
    fn get(&self) -> [u8; 3] {
        self.0.map(|i| {
            unsafe { std::hint::assert_unchecked(i < SIDE_U8) };
            i
        })
    }

    #[inline]
    pub fn pack(self) -> Index {
        let indices = self.get().map(u16::from);
        let strides = [1, SIDE_U16, SIDE_POW2_U16];
        Index::new(core::iter::zip(indices, strides).map(|(i, s)| i * s).sum()).unwrap()
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Index(u16);

impl Index {
    #[inline]
    pub fn new(packed: u16) -> Option<Self> {
        if packed < SIDE_POW3_U16 {
            Some(Self(packed))
        } else {
            None
        }
    }

    #[inline]
    pub fn get(self) -> u16 {
        unsafe { std::hint::assert_unchecked(self.0 < SIDE_POW3_U16) };
        self.0
    }
}

#[doc(hidden)]
#[inline(never)]
pub fn __cargo_asm_pack_an_index(index: Index3) -> Index {
    index.pack()
}
