# Platforms

The same `.rui` files and Rust make an app for each of these.

| | Draws with | Started with | How it was tried |
| --- | --- | --- | --- |
| Linux | Vulkan, or OpenGL | `cargo run` | Every day, and in CI: real windows and a screen reader. |
| Windows | Direct3D 12 or Vulkan, or OpenGL | `cargo run` | In CI: the tests and a real window. By hand in Wine, with Direct3D 12 and OpenGL. |
| macOS | Metal | `cargo run` | Not at all: it compiles, and nobody has run it. |
| Android 8 and newer | Vulkan, or OpenGL | `ruvi android --run` | By hand: a Galaxy A13 (Android 14, 32-bit, Vulkan), and an emulator with Android 16 (OpenGL). |
| iOS 14 and newer | Metal | `ruvi ios --run` | Not at all: it compiles, and nobody has run it. |
| Browsers | WebGL 2 | [on a canvas](web.md) | In Chrome: the examples of this documentation. To show an app, not to ship one. |

## One app for all of them

`src/lib.rs` has the app and a function that runs it, as a new app from `ruvi new` does:

```rust
pub fn run() -> Result<(), ruvi::Error> {
    ruvi::launch(ui::WINDOW, ui::UiState::new(), ())
}
ruvi::mobile!(run);
```

`main` calls `run()`; Android has no `main`, and `ruvi::mobile!` is how it starts the app.

- **Files** go in `ruvi::data_dir("my-app")`, which is the right folder on each system. An app on a phone isn't started in a folder it can write to.
- **Layout**: a phone is about 400 pixels wide. Use `flex-wrap`, `w-full` and the `md:` variants, and test with `Screen::with_size(state, 400.0, 800.0)`.
- **Fingers**: a tap clicks, a swipe scrolls, a long press is `@contextmenu`, and `@drag` follows the finger. There is no `hover:` and no tooltip. `screen.tap("Save")`, `screen.swipe(from, to)` and `screen.long_press("Save")` do the same in tests.
- **Shortcuts**: `@keydown.ctrl.s` is Cmd+S on a Mac.

## Files that are dropped

| | |
| --- | --- |
| Windows, macOS, Linux with X11 | `@drop-files` and `@drag-files` work, and so do `<file>` and `<uploader>`. |
| Linux with Wayland | Nothing arrives: winit, which ruvi's windows are made with, doesn't pass it on. Buttons that open a dialog work. An app started with `WAYLAND_DISPLAY=` in front runs through X11 and can take drops. |
| Browsers, phones | Neither drops nor dialogs. |

## Helpers

| | Desktops | Android | iOS | Browsers |
| --- | --- | --- | --- | --- |
| [Settings that stay](helpers.md#settings-that-stay) | yes | yes | yes | yes, in `localStorage` |
| [Links](helpers.md#links) | yes | yes | an error | yes |
| [Saving a file](helpers.md#saving-a-file) | yes | an error | an error | a download |
| [Fullscreen](helpers.md#the-window) | yes | no | yes | after a click |
| [Minimize, maximize, move](helpers.md#the-window) | yes | no | no | no |

Of these, only the parts without a system in them were tried: in tests, and links on Linux with a stand-in for `xdg-open`. For Android and browsers they compile; for Windows, macOS and iOS not even that was checked.

## Android

```sh
cargo install ruvi-cli
rustup target add aarch64-linux-android x86_64-linux-android

ruvi android --run       # on the phone or emulator that is connected
ruvi android --release   # an .apk for arm64 phones, to give to others
```

It needs the Android SDK with build tools, a platform and the NDK 28 or newer; Android Studio's SDK Manager has them all. There is no Gradle project and no Java code. Title, `app-id` and `icon` (a PNG) are the window's. What the app prints is in `adb logcat`, under `RustStdoutStderr`.

Set `RUVI_KEYSTORE` and `RUVI_KEYSTORE_PASSWORD` to sign with your own key. Without them it is signed with the key for debug builds, which is fine to try it, but not to publish. Google Play wants an `.aab`, which `ruvi android` doesn't make yet.

Back does what Escape does: it closes a dialog or a menu. With nothing open the app goes to the background.

## iOS

```sh
rustup target add aarch64-apple-ios-sim
ruvi ios --run    # in the simulator that is open
```

It needs a Mac with Xcode. `--target aarch64-apple-ios` makes an app for a real phone, which you have to sign yourself with `codesign` and a certificate from Apple.

## What doesn't work yet

- **Phones**
  - Typing is by single letters: no suggestions, swiping over keys, emoji, or scripts the keyboard composes, like Japanese.
  - No handles to select text with, and no menu to copy or paste. The shortcuts of a connected keyboard work.
  - `ruvi::Files` has no dialogs to show, and answers as if the user cancelled.
  - One window: `ruvi::open_window` is for desktops.
  - Screen readers can't read an app on Android.
  - `<theme mode="auto">` is dark: the phone isn't asked.
- **iOS**: the keyboard covers the lower part of the page, and what is copied stays in the app.
- **`ruvi dev`**, the dev tools with hot reload, is only tried on Linux. On Windows it is new: CI checks that it compiles, and nobody has used it there yet.
