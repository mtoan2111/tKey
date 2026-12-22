# tKey 0.3.10

tKey là bản phái sinh độc lập từ X-UniKey 1.0.4 của Phạm Kim Long và nhóm UniKey.
Phần mã mới của tKey được phát hành theo GNU GPL phiên bản 2 hoặc mới hơn (LICENSE).
Các tệp gốc giữ nguyên thông báo bản quyền và giấy phép riêng. Một số thành phần ghi GPL-2.0-or-later,
một số ghi LGPL-2.0-or-later. COPYING và AUTHORS đi kèm là bản từ X-UniKey.

Ngày 17/12/2026, tKey chuyển bảng ghép âm và quy tắc đặt dấu X-UniKey sang Rust
trong core/engine.rs, thêm gõ tắt, phím tắt và giao diện mới. Thư mục x-unikey-1.0.4
giữ bản gốc để tham khảo. Ứng dụng macOS dùng SwiftUI và Rust. Ứng dụng Windows
dùng Rust, Win32 và các thư viện windows-rs của Microsoft (windows/Microsoft-MIT.txt).
Khi phân phối bản chạy, hãy kèm mã nguồn tương ứng và các tệp dựng trong tKey-source.zip.

Từ bản 0.3.0, core/vietnamese.tsv và core/codec.rs dùng các bảng Việt hoá
của Phạm Kim Long trong x-unikey-1.0.4/src/vnconv/data.cpp, chuyển sang
UTF-8 và chuẩn hoá cột nguyên âm ghép dấu thanh. core/method.rs đọc sơ đồ
phím theo doc/keymap-syntax. Mã chuyển đổi mới phát hành theo GPL v2+.
