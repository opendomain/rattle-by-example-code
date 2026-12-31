fn main() {
    // What a build script prints, Cargo reads.
    println!("cargo::rerun-if-changed=prices.txt");
    println!("cargo::rustc-cfg=shop_demo");
    println!("cargo::rustc-env=SHOP_NAME=Corner Print");
    println!("cargo::warning=using demo prices");
}
