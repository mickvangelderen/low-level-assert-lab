use std::hint::black_box;

use low_level_assert_lab::{Index, Index3};
use no_panic::no_panic;

#[inline(never)]
#[no_panic]
fn index3_pack(index: Index3) -> Index {
    index.pack()
}

fn main() {
    // NOTE: The compiler does not emit index3_pack at all if this line is
    // uncommented. It won't trigger the no-panic link error. That is why we
    // need two test cases: one to assert the debug build does fail to link, and
    // another one to assert that the compiler can optimize the error handline
    // out.
    black_box(index3_pack(black_box(Index3::new([0, 0, 0]).unwrap())));
}
