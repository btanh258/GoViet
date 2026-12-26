//! Index sorted line-based dictionaries at compile time. Lookups do not allocate.
pub const fn count(data: &[u8]) -> usize {
    let (mut i, mut n) = (0, 0);
    while i < data.len() {
        if data[i] == b'\n' {
            n += 1;
        }
        i += 1;
    }
    n
}
pub const fn index<const N: usize>(data: &[u8]) -> [u16; N] {
    assert!(data.len() <= u16::MAX as usize);
    let mut offsets = [0; N];
    let (mut i, mut n) = (0, 0);
    while i < data.len() {
        if data[i] == b'\n' {
            n += 1;
            offsets[n] = (i + 1) as u16;
        }
        i += 1;
    }
    assert!(n + 1 == N && i > 0 && data[i - 1] == b'\n');
    offsets
}
pub fn contains(data: &[u8], offsets: &[u16], key: &[u8]) -> bool {
    let count = offsets.len() - 1;
    let i = offsets[..count].partition_point(|&offset| {
        let tail = &data[offset as usize..];
        &tail[..tail.len().min(key.len())] < key
    });
    if i == count {
        return false;
    }
    let start = offsets[i] as usize;
    let end = offsets[i + 1] as usize - 1;
    data[start..end]
        .strip_suffix(b"\r")
        .unwrap_or(&data[start..end])
        == key
}
