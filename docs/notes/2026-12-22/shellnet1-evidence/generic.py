from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops/bernstein.rs')
s=p.read_text().replace('/// Exact binomial coefficient `C(n, k)` as `f64` for `n <= 24`.','''/// Exact through n=40 (the cone net reaches 5*8-1). Even 40*C(40,20) < 2^53.''')
s=s.replace('struct Bern2 {','struct Bern2<T = f64> {').replace('pub(super) c: Vec<f64>,','pub(super) c: Vec<T>,')
i=s.index('impl Bern2 {')
j=s.index('    pub(super) fn split_u')
a=s[i:j]
b=a[a.index('    pub(super) fn max_abs'):a.index('    pub(super) fn scale(')]
a=a.replace(b,'').replace('impl Bern2 {','''// The cone proof encloses every coefficient in an interval, including the
// Bernstein product weights. The plane and cylinder proofs use f64.
impl<T> Bern2<T>
where
    T: Copy + From<f64> + std::ops::Add<Output=T> + std::ops::Sub<Output=T>
        + std::ops::Mul<Output=T> + std::ops::Div<Output=T>,
{''')
a=a.replace('Vec<f64>','Vec<T>').replace(' -> f64',' -> T').replace('v: f64','v: T').replace('s: f64','s: T').replace('vec![0.0;', 'vec![T::from(0.0);')
a=a.replace('binom(', 'T::from(binom(').replace(')).collect()', '))).collect()').replace('self.p as f64;', 'T::from(self.p as f64);').replace('self.q as f64;', 'T::from(self.q as f64);').replace('out[row + j + l] +=','out[row + j + l] = out[row + j + l] +')
p.write_text(s[:i]+a+'}\n\nimpl Bern2 {\n'+b+s[j:])
