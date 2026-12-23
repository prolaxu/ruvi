//! `ruvi android` and `ruvi ios`: an `.apk` for Android, or an `.app` for the
//! iOS simulator. No Gradle, no Java code and no Xcode project.
//!
//! Title, app id and icon are those of the window, and the app's `src/lib.rs`
//! needs `ruvi::mobile!(run)`.

use crate::term::{fail, green, note};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

type Result<T = ()> = std::result::Result<T, String>;

/// The oldest Android it runs on: 8.0.
const MIN_SDK: u32 = 26;
const MIN_IOS: &str = "14.0";

pub const HELP: &str = "\
Makes a phone app: an .apk for Android, or an app for the iOS simulator. Its
title, id and icon are the window's.

Usage: ruvi android [options]
       ruvi ios [options]       on a Mac, with Xcode

  --run               start it, on the phone or emulator that is connected
  --release           small and quick, to give to others
  -p, --package <p>   the app, in a workspace with several
  --ui <file>         its window, if that isn't ui/app.rui
  --target <triple>   build for this processor

Android needs its SDK with build tools, a platform and the NDK 28 or newer,
all from Android Studio's SDK Manager. ANDROID_HOME says where they are, if
not in the usual place. RUVI_KEYSTORE and RUVI_KEYSTORE_PASSWORD sign the app
with your own key.";

struct Args {
    package: Option<String>,
    ui: String,
    release: bool,
    run: bool,
    target: Option<String>,
}

pub fn run(system: &str, all: Vec<String>) -> ExitCode {
    let done = args(all.into_iter()).and_then(|a| {
        crate::in_a_package()?;
        match system {
            "ios" => ios(&a),
            _ => android(&a),
        }
    });
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(e),
    }
}

fn args(mut all: impl Iterator<Item = String>) -> Result<Args> {
    let mut a = Args {
        package: None,
        ui: "ui/app.rui".into(),
        release: false,
        run: false,
        target: None,
    };
    while let Some(arg) = all.next() {
        let mut value = || all.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "-p" | "--package" => a.package = Some(value()?),
            "--ui" => a.ui = value()?,
            "--target" => a.target = Some(value()?),
            "--release" => a.release = true,
            "--run" => a.run = true,
            _ => return Err(format!("there is no option `{arg}`; --help lists them")),
        }
    }
    Ok(a)
}

/// What the package says about the app.
struct App {
    /// The package's name.
    name: String,
    dir: PathBuf,
    version: String,
    title: String,
    /// Like `org.example.notes`: both systems want at least two parts.
    id: String,
    icon: Option<PathBuf>,
}

impl App {
    fn find(a: &Args) -> Result<Self> {
        let mut c = cargo();
        c.arg("pkgid");
        if let Some(p) = &a.package {
            c.args(["-p", p]);
        }
        // `path+file:///home/me/app#name@0.1.0`, or `#0.1.0` when the folder
        // has the package's name.
        let id = output(&mut c)?;
        let odd = || format!("cargo pkgid said {id:?}");
        let (path, rest) = id.trim().split_once('#').ok_or_else(odd)?;
        let path = path.split_once("file://").ok_or_else(odd)?.1;
        // `/C:/me/app` on Windows.
        let dir = PathBuf::from(match cfg!(windows) {
            true => path.trim_start_matches('/'),
            false => path,
        });
        let folder = dir.file_name().map(|n| n.to_string_lossy().into_owned());
        let (name, version) = match rest.split_once('@') {
            Some((n, v)) => (n.to_string(), v.to_string()),
            None => (folder.ok_or_else(odd)?, rest.to_string()),
        };
        let ui = dir.join(&a.ui);
        let about = ruvi_build::about(&ui).map_err(|e| e.to_string())?;
        Ok(App {
            id: app_id(about.app_id.as_deref().unwrap_or(&name)),
            title: about.title,
            icon: about.icon,
            name,
            dir,
            version,
        })
    }

    /// The version as one number that grows: 1.2.3 is 1002003.
    fn version_code(&self) -> u32 {
        let numbers = self.version.split(['.', '-', '+']).take(3);
        let code = numbers.fold(0u32, |n, v| {
            n.saturating_mul(1000)
                .saturating_add(v.parse::<u32>().unwrap_or(0).min(999))
        });
        code.max(1)
    }
}

/// An id both systems take: letters, digits and dots, in at least two parts
/// that begin with a letter.
fn app_id(from: &str) -> String {
    let clean = |part: &str| {
        let ok = |c: char| c.is_ascii_alphanumeric();
        let part: String = part.chars().filter(|&c| ok(c)).collect();
        match part.starts_with(|c: char| c.is_ascii_alphabetic()) {
            true => part,
            false => format!("a{part}"),
        }
    };
    let parts: Vec<String> = from.split('.').map(clean).collect();
    match parts.len() {
        1 => format!("app.{}", parts[0]),
        _ => parts.join("."),
    }
}

fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()))
}

fn exec(c: &mut Command) -> Result {
    let name = c.get_program().to_string_lossy().into_owned();
    match c.status() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("{name} failed ({s})")),
        Err(e) => Err(format!("can't run {name}: {e}")),
    }
}

fn output(c: &mut Command) -> Result<String> {
    let name = c.get_program().to_string_lossy().into_owned();
    let out = c.stderr(Stdio::inherit()).output();
    let out = out.map_err(|e| format!("can't run {name}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{name} failed ({})", out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Runs a cargo build that says in JSON what it made, and finds the file for
/// `key` that ends with `end`. Every string in quotes, `\\` for `\`.
fn built(c: &mut Command, key: &str, end: &str) -> Result<PathBuf> {
    c.args(["--message-format", "json-render-diagnostics"]);
    let out = output(c)?;
    let found = out.lines().rev().find_map(|line| {
        let list = line.split_once(&format!("\"{key}\":"))?.1;
        let mut quoted = list.split('"').skip(1).step_by(2);
        quoted.find(|s| s.ends_with(end) && !s.is_empty())
    });
    let found = found.ok_or("cargo built no app; does src/lib.rs have ruvi::mobile!(run)?")?;
    Ok(PathBuf::from(found.replace("\\\\", "\\")))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}

fn write(path: &Path, text: &str) -> Result {
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// An empty folder for the parts of the app.
fn folder(app: &App, built: &Path, system: &str) -> Result<PathBuf> {
    // `built` is in `target/TRIPLE/debug` or deeper.
    let mut target = built.to_path_buf();
    while target
        .file_name()
        .is_some_and(|n| n != "debug" && n != "release")
    {
        target.pop();
    }
    let dir = target.join(system).join(&app.name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

// ---- Android ----

struct Sdk {
    tools: PathBuf,
    platform: PathBuf,
    /// The platform's number: what the app says it was made for.
    level: u32,
    ndk_bin: PathBuf,
    adb: PathBuf,
}

/// The folder in `dir` with the highest version, and that.
fn newest(dir: &Path) -> Option<(Vec<u32>, PathBuf)> {
    let all = std::fs::read_dir(dir).ok()?.flatten();
    let versions = all.filter_map(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        let name = name.strip_prefix("android-").unwrap_or(&name);
        // Not previews, like 36.1.0-rc1.
        let v: Option<Vec<u32>> = name.split('.').map(|n| n.parse().ok()).collect();
        Some((v?, e.path()))
    });
    versions.max()
}

impl Sdk {
    fn find() -> Result<Self> {
        let var = |n: &str| std::env::var_os(n).map(PathBuf::from);
        let home = var("HOME");
        let usual = [
            var("ANDROID_HOME"),
            var("ANDROID_SDK_ROOT"),
            home.as_ref().map(|h| h.join("Android/Sdk")),
            home.as_ref().map(|h| h.join("Library/Android/sdk")),
            var("LOCALAPPDATA").map(|h| h.join("Android\\Sdk")),
        ];
        let sdk = usual.into_iter().flatten().find(|p| p.is_dir());
        let sdk = sdk.ok_or("no Android SDK found; install Android Studio, or set ANDROID_HOME")?;
        let need = |what: &str| {
            let dir = sdk.join(what);
            newest(&dir).ok_or(format!(
                "{} is empty; get it in Android Studio's SDK Manager",
                dir.display()
            ))
        };
        let (level, platform) = need("platforms")?;
        let ndk = match var("ANDROID_NDK_HOME") {
            Some(p) => p,
            None => need("ndk")?.1,
        };
        let host = match std::env::consts::OS {
            "macos" => "darwin-x86_64",
            "windows" => "windows-x86_64",
            _ => "linux-x86_64",
        };
        Ok(Sdk {
            tools: need("build-tools")?.1,
            platform: platform.join("android.jar"),
            level: level[0],
            ndk_bin: ndk.join("toolchains/llvm/prebuilt").join(host).join("bin"),
            adb: sdk.join("platform-tools/adb"),
        })
    }

    fn tool(&self, name: &str) -> Command {
        Command::new(self.tools.join(name))
    }

    /// `apksigner` is a script.
    fn signer(&self) -> Command {
        match cfg!(windows) {
            true => self.tool("apksigner.bat"),
            false => self.tool("apksigner"),
        }
    }
}

/// What Android calls the processor of a Rust target.
fn abi(target: &str) -> Result<&'static str> {
    Ok(match target {
        "aarch64-linux-android" => "arm64-v8a",
        "armv7-linux-androideabi" => "armeabi-v7a",
        "x86_64-linux-android" => "x86_64",
        "i686-linux-android" => "x86",
        _ => return Err(format!("{target} is no Android target")),
    })
}

/// The target of the phone or emulator that is connected.
fn connected(sdk: &Sdk) -> Option<&'static str> {
    let mut c = Command::new(&sdk.adb);
    c.args(["shell", "getprop", "ro.product.cpu.abi"]);
    let out = c.stderr(Stdio::null()).output().ok()?;
    match String::from_utf8_lossy(&out.stdout).trim() {
        "x86_64" => Some("x86_64-linux-android"),
        "armeabi-v7a" => Some("armv7-linux-androideabi"),
        "arm64-v8a" => Some("aarch64-linux-android"),
        _ => None,
    }
}

fn android(a: &Args) -> Result {
    let app = App::find(a)?;
    let sdk = Sdk::find()?;
    let target = match &a.target {
        Some(t) => t.as_str(),
        None if a.run => {
            connected(&sdk).ok_or("no phone or emulator is connected (adb devices)")?
        }
        None => "aarch64-linux-android",
    };
    let abi = abi(target)?;

    // The NDK's clang links, and compiles what C there is.
    let clang_target = target.replace("armv7-", "armv7a-");
    let script = if cfg!(windows) { ".cmd" } else { "" };
    let clang = sdk
        .ndk_bin
        .join(format!("{clang_target}{MIN_SDK}-clang{script}"));
    if !clang.exists() {
        return Err(format!(
            "{} is missing; the NDK is too old",
            clang.display()
        ));
    }
    let exe = if cfg!(windows) { ".exe" } else { "" };
    let ar = sdk.ndk_bin.join(format!("llvm-ar{exe}"));
    let mut c = cargo();
    c.current_dir(&app.dir)
        .args([
            "rustc",
            "--lib",
            "--crate-type",
            "cdylib",
            "--target",
            target,
        ])
        .args(["-p", &app.name])
        .env(
            format!(
                "CARGO_TARGET_{}_LINKER",
                target.to_uppercase().replace('-', "_")
            ),
            &clang,
        )
        .env(format!("CC_{target}"), &clang)
        .env(format!("AR_{target}"), &ar);
    if a.release {
        c.arg("--release");
    }
    let lib = built(&mut c, "filenames", ".so")?;

    let dir = folder(&app, &lib, "android")?;
    let mut link = sdk.tool("aapt2");
    link.current_dir(&dir)
        .args([
            "link",
            "-o",
            "app.apk",
            "--manifest",
            "AndroidManifest.xml",
            "-I",
        ])
        .arg(&sdk.platform)
        .args(["--min-sdk-version", &MIN_SDK.to_string()])
        .args(["--target-sdk-version", &sdk.level.to_string()])
        .args(["--version-code", &app.version_code().to_string()])
        .args(["--version-name", &app.version]);
    if !a.release {
        link.arg("--debug-mode");
    }
    let icon = app.icon.as_ref();
    let icon = icon.filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")));
    if let Some(png) = icon {
        let res = dir.join("res/mipmap-xxxhdpi");
        std::fs::create_dir_all(&res).map_err(|e| e.to_string())?;
        std::fs::copy(png, res.join("icon.png")).map_err(|e| format!("{}: {e}", png.display()))?;
        exec(
            sdk.tool("aapt2")
                .current_dir(&dir)
                .args(["compile", "--dir", "res", "-o", "res.zip"]),
        )?;
        link.arg("res.zip");
    }
    write(
        &dir.join("AndroidManifest.xml"),
        &manifest(&app, &lib, icon.is_some()),
    )?;
    exec(&mut link)?;

    // Not compressed, so Android maps it from the .apk instead of unpacking
    // a second copy.
    let name = lib.file_name().unwrap_or_default().to_string_lossy();
    let inside = format!("lib/{abi}/{name}");
    std::fs::create_dir_all(dir.join("lib").join(abi)).map_err(|e| e.to_string())?;
    let packed = dir.join(&inside);
    std::fs::copy(&lib, &packed).map_err(|e| e.to_string())?;
    // The symbols are most of a debug build.
    let strip = sdk.ndk_bin.join(format!("llvm-strip{exe}"));
    exec(Command::new(strip).arg("--strip-unneeded").arg(&packed))?;
    exec(
        sdk.tool("aapt")
            .current_dir(&dir)
            .stdout(Stdio::null())
            .args(["add", "-0", "", "app.apk", &inside]),
    )?;
    let apk = dir.join(format!("{}.apk", app.name));
    exec(
        sdk.tool("zipalign")
            .current_dir(&dir)
            .args(["-P", "16", "-f", "4", "app.apk"])
            .arg(&apk),
    )?;
    sign(&sdk, &apk, a.release)?;
    println!("{} {}", green("Made"), apk.display());

    if a.run {
        exec(Command::new(&sdk.adb).args(["install", "-r"]).arg(&apk))?;
        let start = format!("{}/android.app.NativeActivity", app.id);
        exec(Command::new(&sdk.adb).args(["shell", "am", "start", "-n", &start]))?;
    }
    Ok(())
}

fn manifest(app: &App, lib: &Path, icon: bool) -> String {
    let lib = lib.file_stem().unwrap_or_default().to_string_lossy();
    let lib = lib.strip_prefix("lib").unwrap_or(&lib);
    let icon = if icon {
        "\n        android:icon=\"@mipmap/icon\""
    } else {
        ""
    };
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{id}">
    <uses-permission android:name="android.permission.INTERNET" />
    <application
        android:label="{title}"{icon}
        android:hasCode="false"
        android:extractNativeLibs="false"
        android:enableOnBackInvokedCallback="false"
        android:theme="@android:style/Theme.DeviceDefault.NoActionBar">
        <activity
            android:name="android.app.NativeActivity"
            android:exported="true"
            android:launchMode="singleTask"
            android:windowSoftInputMode="adjustResize"
            android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|keyboard|keyboardHidden|navigation|density|uiMode|fontScale|locale|layoutDirection|colorMode">
            <meta-data android:name="android.app.lib_name" android:value="{lib}" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
"#,
        id = app.id,
        title = escape(&app.title),
    )
}

/// Signs with the key in `RUVI_KEYSTORE` (its password in
/// `RUVI_KEYSTORE_PASSWORD`), or else with the one all debug builds on this
/// machine have.
fn sign(sdk: &Sdk, apk: &Path, release: bool) -> Result {
    let mut c = sdk.signer();
    c.arg("sign");
    if let Some(key) = std::env::var_os("RUVI_KEYSTORE") {
        if std::env::var_os("RUVI_KEYSTORE_PASSWORD").is_none() {
            return Err("RUVI_KEYSTORE needs its password in RUVI_KEYSTORE_PASSWORD".into());
        }
        // Named, not given: other programs can see the arguments of this one.
        c.arg("--ks")
            .arg(key)
            .args(["--ks-pass", "env:RUVI_KEYSTORE_PASSWORD"]);
        return exec(c.arg(apk));
    }
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    let dir = PathBuf::from(home.ok_or("no home folder")?).join(".android");
    let key = dir.join("debug.keystore");
    if !key.exists() {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut new = Command::new("keytool");
        new.args(["-genkeypair", "-keystore"])
            .arg(&key)
            .args(["-storepass", "android", "-keypass", "android"])
            .args(["-alias", "androiddebugkey", "-keyalg", "RSA"])
            .args([
                "-validity",
                "10000",
                "-dname",
                "CN=Android Debug,O=Android,C=US",
            ]);
        exec(&mut new)?;
    }
    c.arg("--ks").arg(key).args(["--ks-pass", "pass:android"]);
    if release {
        note("signed with this machine's debug key; set RUVI_KEYSTORE to use your own, so others can install updates");
    }
    exec(c.arg(apk))
}

// ---- iOS ----

fn ios(a: &Args) -> Result {
    if !cfg!(target_os = "macos") {
        return Err("iOS apps can only be linked on a Mac, with Xcode".into());
    }
    let app = App::find(a)?;
    let target = a.target.as_deref().unwrap_or(match std::env::consts::ARCH {
        "x86_64" => "x86_64-apple-ios",
        _ => "aarch64-apple-ios-sim",
    });
    let mut c = cargo();
    c.current_dir(&app.dir)
        .args(["build", "--bin", &app.name, "--target", target])
        .args(["-p", &app.name])
        .env("IPHONEOS_DEPLOYMENT_TARGET", MIN_IOS);
    if a.release {
        c.arg("--release");
    }
    let exe = built(&mut c, "executable", &app.name)?;
    let dir = folder(&app, &exe, "ios")?;
    let bundle = dir.join(format!("{}.app", app.name));
    std::fs::create_dir_all(&bundle).map_err(|e| e.to_string())?;
    std::fs::copy(&exe, bundle.join(&app.name)).map_err(|e| e.to_string())?;
    write(&bundle.join("Info.plist"), &plist(&app))?;
    println!("{} {}", green("Made"), bundle.display());
    if target == "aarch64-apple-ios" {
        println!("Sign it with codesign and your own certificate to put it on a phone.");
    }
    if a.run {
        exec(
            Command::new("xcrun")
                .args(["simctl", "install", "booted"])
                .arg(&bundle),
        )?;
        exec(Command::new("xcrun").args(["simctl", "launch", "booted", &app.id]))?;
    }
    Ok(())
}

fn plist(app: &App) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key><string>{id}</string>
    <key>CFBundleName</key><string>{title}</string>
    <key>CFBundleDisplayName</key><string>{title}</string>
    <key>CFBundleExecutable</key><string>{name}</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>{version}</string>
    <key>CFBundleVersion</key><string>{code}</string>
    <key>LSRequiresIPhoneOS</key><true/>
    <key>MinimumOSVersion</key><string>{MIN_IOS}</string>
    <key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
    <key>UILaunchScreen</key><dict/>
    <key>UISupportedInterfaceOrientations</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
</dict>
</plist>
"#,
        id = app.id,
        title = escape(&app.title),
        name = app.name,
        version = app.version,
        code = app.version_code(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_have_two_parts() {
        assert_eq!(app_id("my-app"), "app.myapp");
        assert_eq!(app_id("org.example.Notes"), "org.example.Notes");
        assert_eq!(app_id("org.7up"), "org.a7up");
    }

    #[test]
    fn versions_grow() {
        let code = |v: &str| {
            let app = App {
                name: "a".into(),
                dir: PathBuf::new(),
                version: v.into(),
                title: "A & \"B\"".into(),
                id: "app.a".into(),
                icon: None,
            };
            assert!(manifest(&app, Path::new("libmy_a.so"), false).contains("value=\"my_a\""));
            assert!(plist(&app).contains("<string>A &amp; &quot;B&quot;</string>"));
            app.version_code()
        };
        assert_eq!(code("0.0.0"), 1);
        assert!(code("0.1.0") < code("0.1.1") && code("0.9.9") < code("1.0.0"));
        assert_eq!(code("1.2.3-beta"), 1002003);
    }
}
