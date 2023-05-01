fn main() {
    println!("cargo:rustc-link-search=native=./");
    println!("cargo:rustc-link-lib=static=pdfium");
    println!("cargo:rustc-link-search=native=$PDFIUM_STATIC_LIB_PATH");
    println!("cargo:rustc-link-lib=static:-bundle=stdc++");
}
