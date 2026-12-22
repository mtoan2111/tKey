# Dựng, kiểm thử và phát hành tKey

[Quay lại hướng dẫn sử dụng](../README.md)

## Dựng và kiểm thử trên macOS

Thư mục `x-unikey-1.0.4/` giữ bản gốc. Lõi Rust ở `core/`, ứng dụng Win32 bằng Rust ở `windows/` và giao diện SwiftUI ở `macos/`. Bản chạy không liên kết lõi C++ cũ. Tệp `tests/core.cpp` dùng để kiểm thử tương thích qua giao diện C.

Cài Python 3, Rust qua rustup, Xcode và các công cụ dòng lệnh. Chạy các lệnh sau từ thư mục gốc của dự án. Cargo dùng các phiên bản thư viện trong `Cargo.lock`.

```sh
export MACOSX_DEPLOYMENT_TARGET=13.0
rustup target add aarch64-apple-darwin x86_64-apple-darwin
python3 scripts/test.py
python3 scripts/test.py --sanitize
python3 scripts/macos.py
sh scripts/preview.sh
./build/preview
sh scripts/web-test.sh
./build/web-test
```

Bản tự dựng dùng chữ ký cục bộ. Giải nén `dist/tKey-macOS.zip` và kéo `tKey.app` vào Applications. Để ký bằng chứng thư của bạn, đặt biến môi trường `TKEY_SIGN_IDENTITY` trước khi chạy `scripts/macos.py`.

- `--sanitize` bật AddressSanitizer và UndefinedBehaviorSanitizer cho chương trình kiểm thử C++. Cargo chạy các bài kiểm thử Rust.
- `./build/preview` kiểm thử ô nhập AppKit bằng cấu hình riêng và tạo ảnh của tám trang trong `build/`. Để cập nhật ảnh đầu README, chép `build/settings.png` và `build/dark.png` vào `docs/images/` với tên tương ứng `tkey-macos-light.png` và `tkey-macos-dark.png`.
- `./build/web-test` gửi sự kiện trực tiếp đến bốn ô nhập WebKit cục bộ. Cả hai chương trình trên đều không dùng bộ nhận phím toàn hệ thống.

### Kiểm thử tốc độ gõ

Chạy `sh scripts/rapid-test.sh` rồi `./build/rapid-test` trên máy thử có quyền phát sự kiện bàn phím. Mở tKey ở chế độ V, chọn Telex và nguồn nhập ABC, tắt gõ tắt. Không dùng bàn phím hoặc chuyển cửa sổ trong khi thử.

Chương trình gửi phím mẫu qua bộ nhận phím hệ thống vào ba ô AppKit và ba ô WebKit trong cửa sổ riêng. Chương trình dừng khi mất tiêu điểm và tạm chờ khi macOS bật chế độ nhập bảo mật. Khoảng nghỉ 0 ms nghĩa là gửi phím liên tiếp. Tốc độ thực tế phụ thuộc vào hệ điều hành.

## Dựng trực tiếp trên Windows x64

Cần Python 3, Rust MSVC x64, Visual Studio Build Tools với thành phần **Desktop development with C++** và Windows SDK. Chạy các lệnh sau từ thư mục gốc để kiểm thử và tạo `dist/Windows/tKey.exe` cùng `dist/tKey-Windows-x64.zip`. Lần đầu Cargo cần kết nối mạng để tải thư viện.

```powershell
cargo test --locked
python scripts/windows.py
```

## Dựng Windows trên Mac

Dùng Zig 0.13.0 để liên kết và đóng gói tài nguyên. Đặt Zig trong PATH hoặc đặt biến ZIG trỏ tới tệp thực thi. Chạy các lệnh sau để đóng gói bản Windows, mã nguồn và tạo SHA-256.

```sh
rustup target add x86_64-pc-windows-gnu i686-pc-windows-gnu aarch64-pc-windows-gnullvm
python3 scripts/windows.py
TKEY_ARCH=x86 python3 scripts/windows.py
TKEY_ARCH=arm64 python3 scripts/windows.py
python3 scripts/package.py
```

## Phát hành bản mới

1. Tăng phiên bản trong `Cargo.toml`, đồng bộ `Cargo.lock`, manifest Windows và tăng `CFBundleVersion` trong `scripts/macos.py`. Dựng và kiểm thử lại cả hai hệ điều hành. Tạo gói macOS đã ký Developer ID và công chứng, cài cho tài khoản hiện tại. Đặt tên chính xác như ví dụ dưới đây.
2. Trên máy phát hành, dùng công cụ ký với khoá riêng của dự án trong Keychain. Khoá công khai `core/update.pub` đã được nhúng vào ứng dụng. Khoá riêng không nằm trong repo. Giữ nguyên khoá khi phát hành bản kế tiếp. Nếu mất khoá, các bản cũ không thể xác thực khoá thay thế qua kênh cập nhật này.

```sh
swiftc scripts/sign-update.swift -o build/tKey-sign
version=0.3.10
./build/tKey-sign "dist/$version/tKey-$version-macOS.pkg" dist/"$version"/tKey-"$version"-Windows-{x64,x86,arm64}.zip
```

3. Tạo GitHub Release với tag `vX.Y.Z` trỏ đúng commit. Đính kèm bốn gói, bốn tệp `.sig` tương ứng, mã nguồn và bảng SHA-256. Chỉ công khai bản ổn định khi đủ tệp và đánh dấu **Latest**. Việc push commit riêng lẻ không tạo thông báo cập nhật.
4. Chạy `cargo test --locked --lib live_release -- --ignored --nocapture` để kiểm tra tải xuống và chữ ký của cả bốn gói từ bản công khai. Lệnh này không cài đặt.

Xem [NOTICE.md](../NOTICE.md), [LICENSE](../LICENSE) và giấy phép riêng trong mã gốc. Kèm gói mã nguồn tương ứng khi chia sẻ bản chạy.
