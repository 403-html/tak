//! RFC 0235. Sentinel BWT for nonempty blocks of at most 1 MiB.
fn starts(counts: &mut [u32]) {
    let mut at = 0;
    for n in counts {
        let next = at + *n;
        *n = at;
        at = next;
    }
}

pub(super) fn sort(input: &[u8]) -> (Vec<u8>, u32) {
    let n = input.len();
    let mut rank = vec![0u32; n];
    let mut order = vec![0u32; n];
    let mut tmp = vec![0u32; n];
    let mut count = vec![0u32; 257.max(n + 1)];
    for (r, &b) in rank.iter_mut().zip(input) {
        *r = u32::from(b) + 1;
        count[*r as usize] += 1;
    }
    starts(&mut count[..257]);
    for (i, &r) in rank.iter().enumerate() {
        let at = &mut count[r as usize];
        order[*at as usize] = i as u32;
        *at += 1;
    }
    let mut width = 1;
    let mut classes = 256;
    while width < n {
        // Empty second halves come first. The prior order supplies
        // all remaining second halves in nondecreasing rank order.
        count[..=classes].fill(0);
        for &r in &rank {
            count[r as usize] += 1;
        }
        starts(&mut count[..=classes]);
        for i in (n - width..n).chain(
            order
                .iter()
                .filter_map(|&v| (v as usize).checked_sub(width)),
        ) {
            let at = &mut count[rank[i] as usize];
            tmp[*at as usize] = i as u32;
            *at += 1;
        }
        std::mem::swap(&mut tmp, &mut order);
        let mut last = (0, 0);
        classes = 0;
        for &i in &order {
            let i = i as usize;
            let key = (rank[i], rank.get(i + width).copied().unwrap_or(0));
            if key != last {
                classes += 1;
                last = key;
            }
            tmp[i] = classes as u32;
        }
        std::mem::swap(&mut tmp, &mut rank);
        if classes == n {
            break;
        }
        width *= 2;
    }
    let mut out = Vec::with_capacity(n);
    out.push(input[n - 1]);
    let mut primary = 0;
    for (k, i) in order.into_iter().enumerate() {
        if i == 0 {
            primary = (k + 1) as u32;
        } else {
            out.push(input[i as usize - 1]);
        }
    }
    (out, primary)
}

pub(super) fn inverse(data: &[u8], primary: usize) -> Result<Vec<u8>, &'static str> {
    let n = data.len();
    if !(1..=n).contains(&primary) {
        return Err("invalid primary");
    }
    let mut count = [0; 256];
    for &b in data {
        count[b as usize] += 1;
    }
    starts(&mut count);
    let mut links = vec![0u32; n];
    for (i, &b) in data.iter().enumerate() {
        let at = &mut count[b as usize];
        let row = i + usize::from(i >= primary);
        links[*at as usize] = ((row as u32) << 8) | u32::from(b);
        *at += 1;
    }
    let mut row = primary;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        if row == 0 {
            return Err("short BWT cycle");
        }
        let entry = links[row - 1];
        out.push(entry as u8);
        row = (entry >> 8) as usize;
    }
    if row != 0 {
        return Err("invalid BWT cycle");
    }
    Ok(out)
}

pub(super) fn columns(input: &[u8], stride: usize, inverse: bool) -> Vec<u8> {
    let mut out = vec![0; input.len()];
    let mut at = 0;
    for start in 0..stride {
        for i in (start..input.len()).step_by(stride) {
            if inverse {
                out[i] = input[at];
            } else {
                out[at] = input[i];
            }
            at += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_with_suffix_reference() {
        for len in 1..=9 {
            for bits in 0..1usize << len {
                let input: Vec<_> = (0..len)
                    .map(|i| if bits & (1 << i) == 0 { 0 } else { 255 })
                    .collect();
                let mut suffixes: Vec<_> = (0..=len).collect();
                suffixes.sort_by_key(|&i| &input[i..]);
                let primary = suffixes.iter().position(|&i| i == 0).unwrap();
                let expected: Vec<_> = suffixes
                    .into_iter()
                    .filter(|&i| i != 0)
                    .map(|i| input[i - 1])
                    .collect();
                let (data, index) = sort(&input);
                assert_eq!(index as usize, primary);
                assert_eq!(data, expected);
                assert_eq!(inverse(&data, primary).unwrap(), input);
            }
        }
        assert!(inverse(b"aa", 1).is_err());
        assert!(inverse(b"x", 0).is_err());
        assert!(inverse(b"x", 2).is_err());
    }

    #[test]
    fn partial_rows() {
        let data: Vec<_> = (0..1027).map(|i| (i % 251) as u8).collect();
        for lag in [8, 13, 216, 512] {
            assert_eq!(columns(&columns(&data, lag, false), lag, true), data);
        }
    }
}
