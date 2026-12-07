fn runs(data: &[u8]) -> Vec<(u8, usize)> {
    let mut out: Vec<(u8, usize)> = Vec::new();
    for &value in data {
        match out.last_mut() {
            Some((v, count)) if *v == value => *count += 1,
            _ => out.push((value, 1)),
        }
    }
    out
}
fn decode(pairs: &[(u8, usize)]) -> Vec<u8> {
    let mut out = Vec::new();
    for &(value, count) in pairs {
        for _ in 0..count { out.push(value); }
    }
    out
}
fn oracle(data: &[u8]) -> Vec<(u8, usize)> {
    if data.is_empty() { return Vec::new(); }
    let mut cuts = vec![0];
    cuts.extend((1..data.len()).filter(|&i| data[i - 1] != data[i]));
    cuts.push(data.len());
    cuts.windows(2).map(|w| (data[w[0]], w[1] - w[0])).collect()
}
fn visit(raw: &mut Vec<u8>, cases: &mut usize) {
    let got = runs(raw);
    assert_eq!(decode(&got), *raw);
    assert_eq!(oracle(raw), got);
    assert!(got.iter().all(|&(_, count)| count > 0));
    assert!(got.windows(2).all(|w| w[0].0 != w[1].0));
    *cases += 1;
    if raw.len() < 7 {
        for &value in b"abc" {
            raw.push(value);
            visit(raw, cases);
            raw.pop();
        }
    }
}
fn main() {
    let mut cases = 0;
    visit(&mut Vec::new(), &mut cases);
    assert_eq!(cases, 3280);
    let mut mutant = runs(b"a");
    mutant.pop();
    assert_ne!(decode(&mutant), b"a");
    println!("property cases: {cases}");
    println!("omitted-final-run witness: a");
}
