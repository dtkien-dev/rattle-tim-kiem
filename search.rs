use vstd::prelude::*;

verus! {

fn binary_search(v: &[u64], target: u64) -> (result: Option<usize>)
    requires
        forall|i: int, j: int| 0 <= i <= j < v@.len() ==> v@[i] <= v@[j],
    ensures
        match result {
            Some(i) => i < v@.len() && v@[i as int] == target,
            None => forall|i: int| 0 <= i < v@.len() ==> v@[i] != target,
        },
{
    let mut lo: usize = 0;
    let mut hi: usize = v.len();
    while lo < hi
        invariant
            0 <= lo <= hi <= v@.len(),
            forall|i: int, j: int| 0 <= i <= j < v@.len() ==> v@[i] <= v@[j],
            // Ngoài đoạn [lo, hi) không có giá trị cần tìm.
            forall|i: int| 0 <= i < lo ==> v@[i] < target,
            forall|i: int| hi <= i < v@.len() ==> v@[i] > target,
        decreases hi - lo,
    {
        let mid = lo + (hi - lo) / 2;
        let x = v[mid];
        if x == target {
            return Some(mid);
        } else if x < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    None
}

} // verus!

fn main() {
    assert_eq!(binary_search(&[], 5), None);
    assert_eq!(binary_search(&[5], 5), Some(0));
    assert_eq!(binary_search(&[5], 4), None);
    let v = [1, 3, 5, 7, u64::MAX];
    assert_eq!(binary_search(&v, 1), Some(0));
    assert_eq!(binary_search(&v, u64::MAX), Some(4));
    assert_eq!(binary_search(&v, 0), None);
    assert_eq!(binary_search(&v, 4), None);
    println!("Chạy thử: đạt");
}
