use core::ops::{BitOr, Shl, Shr};

use anysize::BitsU32;

pub fn rotate_array_right<
    T: Shl<u32, Output = T> + Shr<u32, Output = T> + BitOr<Output = T> + Copy,
>(
    array: &mut [T],
    amount: BitsU32,
) {
    assert!(BitsU32::of::<T>() > amount);

    if let Some(&first) = array.first() {
        let inv_amount = BitsU32::of::<T>() - amount;

        for i in 0..(array.len() - 1) {
            array[i] = (array[i] >> amount.get()) | (array[i + 1] << inv_amount.get());
        }
        array[array.len() - 1] =
            (array[array.len() - 1] >> amount.get()) | (first << inv_amount.get());
    }
}
pub fn rotate_array_left<
    T: Shl<u32, Output = T> + Shr<u32, Output = T> + BitOr<Output = T> + Copy,
>(
    array: &mut [T],
    amount: BitsU32,
) {
    assert!(BitsU32::of::<T>() > amount);

    if let Some(&last) = array.last() {
        let inv_amount = BitsU32::of::<T>() - amount;
        for i in (1..array.len()).rev() {
            array[i] = (array[i] << amount.get()) | (array[i - 1] >> inv_amount.get());
        }
        array[0] = (array[0] << amount.get()) | (last >> inv_amount.get());
    }
}

#[test]
fn array_rotation_test() {
    let arr: [i32; _] = [
        1, 234567, 89012345, 654321012, 1234, 5432, 123764, 72346, 7563, 71348678, 161, 1312,
    ];
    let mut rotated_array = arr.clone();
    rotate_array_left(&mut rotated_array, BitsU32::new(10));
    rotate_array_right(&mut rotated_array, BitsU32::new(31));
    rotate_array_left(&mut rotated_array, BitsU32::new(21));

    for i in 0..(arr.len()) {
        assert_eq!(arr[i], rotated_array[i]);
    }
}
