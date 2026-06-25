#[allow(unused_imports)]
use ac_library::Dsu;
#[allow(unused_imports)]
use proconio::input;

fn solve() {
    // Uncomment and adjust when the problem has input.
    // input! {
    //     n: usize,
    //     a: [i64; n],
    // }
    //
    // let mut dsu = Dsu::new(n);
    //
    
    input! {
        x: i64,
        y: i64,
    };

    if x * 9 == y * 16 {
        println!("Yes");
    } else {
        println!("No");
    }
}

fn main() {
    solve();
}
