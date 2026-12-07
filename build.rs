fn main() {
    // Win32 native primitives used by sun.awt/windows, java2d GDI, sound, print.
    for lib in [
        "user32", "gdi32", "winmm", "uxtheme", "shell32", "ole32",
        "oleaut32", "comdlg32", "imm32", "winspool", "advapi32", "dsound",
        "kernel32", "userenv", "propsys", "dwmapi", "comctl32", "shlwapi",
        "psapi", "secur32",
    ] {
        println!("cargo:rustc-link-lib={lib}");
    }
}
