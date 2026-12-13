// 12 性能観察: コピーと確保のコスト
//
// 観察点:
//   (1) コピー: 深いコピー（clone）にはコストがかかる。参照（借用）によるアクセスは
//       それを免れる。
//   (2) 確保: 大小さまの個別確保は、一つの連続確保よりも遅い。
// これらは速度ランキングではない — コストは両言語に共通する。要点は桁の差と、
// コピーを明示し・避けられるモデル（move / 借用）である。
//
// コンパイル / 実行（デフォルト最適化 opt-level=0）:
//   rustc exercise.rs -o /tmp/ex12 && /tmp/ex12
use std::hint::black_box;
use std::time::Instant;

fn main() {
    // (1) コピーのコスト
    let n = 1_000_000usize; // 100万 i64 = 8 MB
    let m = 50u32;
    let v: Vec<i64> = vec![1; n];

    // ウォームアップ（確保など安定化）
    for _ in 0..3 {
        let c = v.clone();
        black_box(&c);
    }

    let mut sink = 0usize;
    let t0 = Instant::now();
    for _ in 0..m {
        let c = v.clone(); // 深いコピー: 確保 + 全要素コピー
        sink = sink.wrapping_add(c.len());
    }
    let copy_ms = t0.elapsed().as_secs_f64() * 1000.0;
    black_box(sink);

    let t0 = Instant::now();
    for _ in 0..m {
        let r = &v; // 参照: コピーなし・確保なし
        black_box(r);
    }
    let ref_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let mb = n * std::mem::size_of::<i64>() / 1_000_000;
    println!("(1) コピーのコスト（{} MB, x{}）", mb, m);
    println!("  clone（深いコピー）: {:.1} ms（平均 {:.2} ms/コピー）", copy_ms, copy_ms / m as f64);
    println!("  参照:               {:.1} ms（平均 {:.4} ms/アクセス）", ref_ms, ref_ms / m as f64);

    // (2) 確保のコスト
    let n2 = 100_000usize; // small sample count
    let k = 5u32;

    // ウォームアップ
    for _ in 0..2 {
        let b: Vec<Box<i64>> = (0..n2).map(|_| Box::new(1i64)).collect();
        black_box(&b);
    }

    let mut keep = 0usize;
    let t0 = Instant::now();
    for _ in 0..k {
        let boxes: Vec<Box<i64>> = (0..n2).map(|_| Box::new(1i64)).collect(); // n2 個の個別確保
        keep = keep.wrapping_add(boxes.len());
    } // ここで boxes が破棄される（n2 個の解放）
    let many_ms = t0.elapsed().as_secs_f64() * 1000.0;
    black_box(keep);

    let t0 = Instant::now();
    for _ in 0..k {
        let one: Vec<i64> = vec![1; n2]; // 一つの連続確保
        black_box(&one);
    }
    let one_ms = t0.elapsed().as_secs_f64() * 1000.0;

    println!("(2) 確保のコスト（{} 小サンプル・x{} 回）", n2, k);
    println!("  個別確保（Box x{}）: {:.1} ms", n2, many_ms);
    println!("  連続確保（Vec）:      {:.1} ms", one_ms);
}
