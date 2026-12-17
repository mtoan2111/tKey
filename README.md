# tKey · macOS và Windows 0.2.12

Bộ gõ tiếng Việt dùng lõi Rust kế thừa quy tắc ghép âm của X-UniKey 1.0.4 của Phạm Kim Long. tKey mặc định dùng Telex, Unicode dựng sẵn và cho phép gõ tiếng Việt trên thanh địa chỉ.

**[Tải tKey từ GitHub Releases](https://github.com/mtoan2111/tKey/releases/latest)** · [macOS](https://github.com/mtoan2111/tKey/releases/download/v0.2.12/tKey-0.2.12-macOS.pkg) · [Windows x64](https://github.com/mtoan2111/tKey/releases/download/v0.2.12/tKey-0.2.12-Windows-x64.zip)

## Cập nhật

Từ bản 0.2.12, mở **Giới thiệu → Kiểm tra ngay**. Bản cũ hơn cần cài thủ công một lần. Mặc định, tKey kiểm tra bản ổn định trên GitHub Releases khi mở và định kỳ nếu đã qua 24 giờ kể từ lần kiểm tra trước. Bạn có thể tắt kiểm tra hoặc tải sẵn. Dữ liệu tải sẵn chỉ giữ trong bộ nhớ đến khi thoát.

Ứng dụng chỉ cài khi bạn đồng ý và chữ ký Ed25519 khớp với phiên bản, nền tảng và nội dung gói. Trên Mac, tKey kiểm tra thêm bộ cài bằng Gatekeeper, cài vào `~/Applications` và mở lại. Nếu ứng dụng nằm ngoài thư mục này, dùng bộ cài thủ công. Trên Windows, hãy để ứng dụng trong thư mục có quyền ghi. tKey giữ tệp cũ với đuôi `.bak` và mở lại sau khi thay `tKey.exe`. Gói ZIP có chữ ký cập nhật riêng. Tệp EXE chưa có chữ ký Authenticode.

## Dùng trên macOS

1. Thoát tKey nếu đang chạy, mở `tKey-0.2.12-macOS.pkg` và làm theo hướng dẫn. Mở **~/Applications/tKey.app** sau khi cài đặt. Bộ cài đã được Apple công chứng, dùng cho cả Intel và Apple Silicon từ macOS 13. Nếu tự dựng bằng `scripts/macos.py`, giải nén `dist/tKey-macOS.zip` rồi kéo **tKey.app** vào Applications. Bản tự dựng mặc định dùng chữ ký cục bộ.
2. Chọn nguồn nhập **ABC** hoặc **U.S.**. Tắt bộ gõ tiếng Việt khác, kể cả Telex tích hợp của macOS. Nếu hai bộ gõ cùng chạy, macOS vẫn có thể gạch chân chữ đang soạn và xử lý phím hai lần.
3. Thử gõ ngay trong ô **Gõ thử**. Để dùng ở ứng dụng khác, nhấn **Mở Trợ năng** và bật tKey trong **Privacy & Security → Accessibility**. Nếu vẫn thấy “Chỉ gõ thử trong tKey”, thoát hẳn rồi mở lại. Khi thay bản ký cục bộ, có thể cần chọn lại đúng tệp trong Trợ năng.
4. Nhấn **Thu gọn** để giữ tKey trên thanh menu. Bấm **V** hoặc **E** để mở lại cài đặt. Chọn **Thoát tKey** để dừng hẳn.

### Đã bật Trợ năng mà vẫn chỉ gõ thử được

Giữ một bản chính ở vị trí cố định, chẳng hạn `~/Applications/tKey.app`. Thoát các bản tKey cũ trước khi mở bản mới. Cùng tên hiển thị có thể có nhiều bản với chữ ký khác nhau. Với bản ký cục bộ, khi cập nhật mã thực thi, macOS có thể cần bạn cấp quyền lại.

1. Bấm đường dẫn trong thông báo của tKey để chọn đúng ứng dụng trong Finder.
2. Nếu tKey báo thiếu Trợ năng, vào **Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Trợ năng**. Chọn riêng mục tKey cũ, bấm **−**, sau đó bấm **+** để chọn đúng tệp ở bước 1 và bật công tắc. Trong hộp chọn tệp có thể nhấn **⌘⇧G** và nhập đường dẫn.
3. Quay lại tKey, nhấn **Kiểm tra lại**. Nếu macOS yêu cầu thoát và mở lại, hãy làm theo. Chỉ kiểm tra **Giám sát đầu vào** khi ứng dụng báo Trợ năng đã bật nhưng không nhận được phím và chỉ rõ mục này.
4. Khi hiện **tKey đang chạy nền**, thử gõ `oo` trong TextEdit với nguồn nhập ABC. Nếu cho ra `ô` thì bộ gõ đã hoạt động ngoài tKey.

Xem [hướng dẫn Trợ năng của Apple](https://support.apple.com/guide/mac-help/allow-accessibility-apps-to-access-your-mac-mh43185/mac). Nếu tự dựng bản cập nhật với chứng thư ký mã, đặt biến môi trường `TKEY_SIGN_IDENTITY` thành tên danh tính ký mã của bạn để dùng nhất quán qua các lần dựng.

## Dùng trên Windows

Giải nén `tKey-0.2.12-Windows-x64.zip` và mở **tKey.exe** trên Windows 10 hoặc 11 x64. Chọn bàn phím **ENG US** và tắt các bộ gõ tiếng Việt khác. Bản này chạy trực tiếp. Ứng dụng chạy với quyền cao hơn tKey có thể từ chối thao tác chèn chữ.

Chọn **Kiểu gõ** để đổi giữa Telex và VNI. Trong **Phím tắt**, bấm tổ hợp phím hiện tại để chọn phím khác. Biểu tượng trong khay hệ thống hiện **V** khi bật tiếng Việt và **E** khi gõ nguyên văn. Bấm biểu tượng để mở lại cửa sổ hoặc bấm chuột phải để đổi chế độ hay thoát.

## Quy tắc gõ

Theo mặc định, **Ctrl + Shift + Space** chuyển giữa tiếng Việt và gõ nguyên văn trên cả hai hệ điều hành. Để chỉ dùng **Ctrl + Shift**, vào **Phím tắt → Chuyển Việt / Anh** và chọn **Ctrl + Shift** (trên Mac là **⌃ ⇧**). Nhấn hai phím cùng lúc rồi thả cả hai để chuyển chế độ. Nếu nhấn thêm phím khác, chẳng hạn khi dùng Ctrl + Shift + K, tKey sẽ không chuyển chế độ.

| Phím | Kết quả Telex | Phím VNI tương đương |
| --- | --- | --- |
| w, W | ư, Ư | u7, U7 |
| ww, WW | w, W | w, W |
| [[, ]] | [, ] | [, ] |
| {{, }} | {, } | {, } |
| ], [ | ư, ơ | u7, o7 |
| }, { | Ư, Ơ | U7, O7 |
| ]s, [f | ứ, ờ | u71, o72 |
| uw, ow, aw | ư, ơ, ă | u7, o7, a8 |
| nooij, nhaanj | nội, nhận | no6i5, nha6n5 |
| zoo, zooo | zô, zoo | zo6, zoo |
| oo, oos | ô, ố | o6, o61 |
| tieengs Vieetj | tiếng Việt | tie6ng1 Vie6t5 |
| oo rồi Backspace | Xoá hết chữ ô | o6 rồi Backspace |

- Chữ **ô** nhập trực tiếp được giữ nguyên. Kiểu đặt dấu mới cho **hoà** và kiểu mặc định cho **hòa**.
- Trong ô văn bản, gõ `thw` để được **thư**, `][` để được **ươ** và `[[]]` để được **[]**.
- Dùng **⌘L** hoặc **Ctrl+L** để vào thanh địa chỉ. Ở đây, `w` và `www` giữ nguyên. Khi bật **Tiếng Việt trên thanh địa chỉ**, bạn vẫn có thể gõ `uw` hoặc `]` để được **ư**, `oo` để được **ô**. Khi nhập tên miền có hai chữ o như google.com, chuyển sang E hoặc tắt tuỳ chọn này.
- tKey gửi ký tự Unicode trực tiếp, không tạo vùng văn bản chờ xác nhận. Khi nhấn Backspace, ứng dụng đích tự xoá. Ứng dụng vẫn có thể gạch chân để kiểm tra chính tả hoặc xoá phần gợi ý trước nếu đang bôi chọn.

### Gõ nhanh và dấu cách

Bạn có thể nhấn Backspace liên tục để xoá nhiều từ, rồi sửa dấu của từ còn lại. Gõ `khachs f`, xoá chữ `f` và khoảng trắng rồi nhấn `f` để được **khàch**. Gõ `khachsf` hay `khafch` cũng cho cùng kết quả. Với kiểu đặt dấu cũ, xoá `n` trong **hoàn** sẽ chuyển dấu về **hòa**.

Hai bộ đệm cố định, mỗi bộ 512 phần tử, lưu ký tự đã ghép và thông tin phím trong phiên gõ. Khi gần đầy, tKey bỏ phần cũ từ khoảng giữa đến hết một từ, tương tự X-UniKey 1.0.4. Độ dài có thể xoá ngược thay đổi theo thời điểm và độ dài các từ. Khi không có ranh giới phù hợp, chuỗi quá dài sẽ bị bỏ khỏi bộ đệm. Không khôi phục từ đã gõ trước khi mở tKey, dán từ clipboard hoặc nằm ngoài bộ đệm. Đổi ô nhập, điều hướng con trỏ, nhập ở ô bảo mật được nhận diện hoặc bung từ gõ tắt sẽ kết thúc phiên ghép chữ. Thanh địa chỉ được nhận diện không lưu các từ trước.

Ví dụ, gõ `ddang`, nhấn Space, Backspace rồi gõ `s` sẽ được **đáng**. Nếu từ đã có dấu sắc như **khuyến**, gõ lại `s` sau khi xoá dấu cách sẽ giữ nguyên **khuyến**.

Khi gõ `tooi thif sao mooxi`, kết quả là “tôi thì sao mỗi”. Phím Space kết thúc từ ngay cả khi phím dấu và chữ đầu từ tiếp theo đến sát nhau. Chỉ các mã gõ tắt khớp mới cần kiểm tra thêm trước khi bung từ. Khi đặt dấu, tKey giữ nguyên phần đầu của từ. Chẳng hạn với `thif`, tKey chỉ thay `i` bằng `ì`. Nếu macOS chưa kịp cập nhật vị trí con trỏ, tKey kiểm tra lại tối đa ba lần trong cùng giới hạn 45 ms. Nếu vẫn chưa đủ ký tự để xoá hoặc đã đổi ô, thao tác thay chữ bị huỷ.

### Gõ trong ô chat trên web và ứng dụng

Trên macOS, tKey yêu cầu trình duyệt Chromium và ứng dụng Electron cung cấp cấu trúc Trợ năng khi chuyển đến ứng dụng đó. Trình duyệt có thể mất vài giây để cung cấp cấu trúc này. tKey kiểm tra ô nhập hoặc vùng chỉnh sửa bao quanh phần tử đang được chọn. Nếu gặp lỗi tạm thời khi hỏi Trợ năng, tKey thử lại một lần trong giới hạn tổng cộng 45 ms cho các truy vấn của một phím. Nếu vẫn không xác định được ô nhập, phím gốc đi qua. Không cấp thêm quyền cho trình duyệt hay tiện ích khác.

Với Teams mới trên macOS, tKey yêu cầu hỗ trợ Trợ năng ở cả ứng dụng chính và các tiến trình WebView2 của Teams. Khi Teams đang ở phía trước, tKey kiểm tra lại để nhận diện tiến trình WebView2 vừa khởi động lại. Với Warp và các ứng dụng khác, tKey hỏi lại một lần khi macOS tạm thời chưa trả về ô đang nhập. Nếu ô thay đổi hoặc không xác định được, tKey huỷ ghép từ. Khi macOS bật Secure Input, tKey để phím gốc đi qua. Không lưu mật khẩu trong danh sách gõ tắt, đặc biệt khi dùng terminal.

Trong ô nhập thông thường trên macOS, tKey gửi phần chữ có dấu bằng sự kiện gốc của phím vừa gõ. Ví dụ khi gõ `cacs` trong Warp, phím `s` mang chuỗi `ác` sau khi hai chữ `ac` được xoá. Trình duyệt, Teams và ChatGPT/Codex nhận từng ký tự để tương thích với ô nhập nhúng. Khi xoá vùng đang bôi chọn hoặc ký tự cuối cùng ở đầu ô, tKey huỷ từ đang ghép nếu ứng dụng cung cấp vị trí con trỏ. Với những ô như terminal không cung cấp vị trí đó, nên để ý kết quả sau khi sửa giữa dòng.

Spotlight có cửa sổ nổi và có thể giữ ứng dụng trước đó ở trạng thái hoạt động. tKey kiểm tra riêng cửa sổ và ô tìm kiếm của Spotlight trước khi thay chữ. Không bung từ gõ tắt trong Spotlight. Khi mở ChatGPT/Codex trên Mac lần đầu, có thể cần chờ vài giây để ô nhập xuất hiện trong Trợ năng. Thử `cacs kieemr tra` để kiểm tra “các kiểm tra”. Để kiểm tra Warp, gõ `cacs xoas nhaamf` ở dòng trống và không nhấn Enter. Tuỳ kiểu đặt dấu, kết quả là “các xoá nhầm” hoặc “các xóa nhầm”.

Để kiểm tra, chọn nguồn nhập ABC và chế độ V, nhấp vào ô chat trống rồi gõ `nooij dung`, `nhaanj` và `nhinf ddepj`. Kết quả mong đợi là “nội dung”, “nhận” và “nhìn đẹp”. Không cần gửi tin nhắn. Nếu lỗi chỉ xuất hiện ở một ứng dụng, ghi lại tên ứng dụng, loại ô nhập và chuỗi phím mẫu không chứa thông tin cá nhân.

## Tuỳ chỉnh

Cửa sổ tKey hiển thị phiên bản cạnh tên ứng dụng. Dùng **⌘ F** trên Mac hoặc **Ctrl + F** trên Windows để tìm cài đặt. Bạn có thể gõ không dấu, chẳng hạn `go tat`, rồi nhấn Enter để mở kết quả đầu tiên. Các thay đổi được lưu trên máy.

- **Tổng quan** có hai nút V và E ở vị trí cố định. Chọn V để gõ tiếng Việt, E để giữ nguyên phím. Trong **Gõ thử**, ô bên trái hiển thị các phím nhập và bên phải hiển thị kết quả. Chọn **Xoá** để thử chuỗi khác hoặc **Dùng ví dụ** để khôi phục mẫu. Nội dung thử không được lưu khi thoát.
- **Kiểu gõ** cho phép chọn Telex hoặc VNI, đổi cách đặt dấu và quản lý danh sách gõ tắt. **Bảng mã** hiển thị Unicode dựng sẵn, bảng mã duy nhất tKey hỗ trợ.
- **Nâng cao** có chế độ **Theo máy**, **Sáng** và **Tối**, tuỳ chọn mở khi đăng nhập và gõ tiếng Việt trên thanh địa chỉ.
- **Giới thiệu** hiển thị phiên bản, giấy phép và vị trí ứng dụng.

| Tuỳ chọn | Cách dùng |
|---|---|
| Phím tắt Việt / Anh | Chọn Ctrl + Shift + Space, Ctrl + Space, Alt + Z, Ctrl + Alt + Space, Ctrl + Shift + K, Alt + Shift + Z hoặc Ctrl + Shift. Trên Mac, Alt là Option (⌥) và Ctrl là Control (⌃). Một số tổ hợp có thể trùng với phím tắt hệ thống. |
| Mở cùng macOS hoặc Windows | Mặc định tắt. Bật để tự mở tKey khi đăng nhập. Trên Mac, đặt ứng dụng trong Applications và duyệt yêu cầu ở Mục đăng nhập nếu có. Trên Windows, đặt tKey.exe tại vị trí cố định trước khi bật. |
| Đặt dấu tự do | Mặc định bật. Trong Telex, cả `banf` và `bafn` đều ra **bàn**. Nếu tắt, hãy nhập dấu ngay sau nguyên âm, chẳng hạn `bafn`. |
| Gõ tắt | Mặc định tắt. Nhập `tp` và `Thành phố`, chọn **Thêm** hoặc **Lưu**. Lưu một mục sẽ bật gõ tắt. Gõ `tp` rồi nhấn Space để nhận **Thành phố** kèm một khoảng trắng. |

Mỗi từ viết tắt dùng 1–16 ký tự A–Z hoặc 0–9, không phân biệt hoa thường. Cụm thay thế dài tối đa 60 đơn vị UTF-16, một số emoji chiếm nhiều đơn vị. Để sửa, bấm biểu tượng bút trên Mac hoặc chọn dòng trên Windows, thay nội dung rồi lưu cùng mã viết tắt. Xoá bằng biểu tượng thùng rác hoặc nút Xoá. Các mục được lưu cục bộ ở dạng văn bản, tránh lưu mật khẩu. Gõ tắt không mở rộng khi đã sửa từ bằng Backspace hoặc trong thanh địa chỉ được nhận diện.

### Ứng dụng loại trừ

Vào **Ứng dụng loại trừ** và chọn **Loại trừ** để chỉ định những ứng dụng luôn gõ nguyên văn. Ban đầu danh sách trống. tKey lưu danh sách trên máy, hiển thị **E** khi bạn chuyển sang ứng dụng đã chọn và bỏ qua cả gõ tắt lẫn phím tắt chuyển chế độ. Khi chuyển ra ngoài, tKey dùng lại chế độ Việt hoặc Anh trước đó.

- **macOS** — Bấm tên ứng dụng đang chạy hoặc **Thêm ứng dụng** để chọn một hay nhiều ứng dụng. Bấm **×** để gỡ. tKey nhận diện ứng dụng theo mã định danh gói.
- **Windows** — Bấm **Thêm ứng dụng** rồi chọn ứng dụng đang chạy hoặc **Chọn tệp .exe…**. Để gỡ, chọn một dòng rồi bấm **Gỡ ứng dụng đã chọn**. Quy tắc áp dụng cho mọi ứng dụng có cùng tên tệp .exe, không phân biệt chữ hoa và chữ thường.

Chế độ **Chỉ bật tại đây** dùng lại danh sách và chỉ cho phép tKey hoạt động trong các ứng dụng đã chọn. Nếu danh sách trống, mọi ứng dụng khác đều gõ nguyên văn. Bạn vẫn có thể mở cài đặt tKey để đổi lại.

## Clipboard và quyền riêng tư

Khi gõ tiếng Việt và bung từ, tKey gửi Unicode trực tiếp và không mượn clipboard. Có thể sao chép ảnh, văn bản hoặc URL, gõ tiếng Việt rồi dán như bình thường. tKey không ghi lịch sử gõ ra đĩa hay gửi nội dung gõ lên mạng. Khi kiểm tra cập nhật, tKey kết nối qua HTTPS với GitHub và máy chủ phân phối tệp của GitHub. Yêu cầu có tên và phiên bản ứng dụng. Dữ liệu được lưu là thiết lập, danh sách ứng dụng và các từ gõ tắt trong UserDefaults trên Mac hoặc HKCU\Software\tKey trên Windows. Khi bật tự mở trên Windows, tKey lưu riêng đường dẫn ứng dụng trong mục Run của tài khoản hiện tại.

## Phạm vi và giới hạn

- Trong Spotlight và trên thanh địa chỉ đã nhận diện, tKey chèn tạm một dấu `·` để thay phần gợi ý được chọn rồi xoá dấu này và phần cần đổi, cuối cùng chèn chữ có dấu. Các thao tác được gửi thành một nhóm. Một số trình duyệt, tiện ích tự điền hoặc ô nhập đặc biệt có thể bỏ qua một phần thao tác, để sót dấu hoặc chữ. Việc nhận diện phụ thuộc vào thông tin Trợ năng, UI Automation, tên trình duyệt và phím tắt. Thanh tìm kiếm tự thiết kế trong trang web có thể hoạt động khác.
- Chỉ dùng với bố cục phím Latin thông thường. tKey bỏ qua các ô bảo mật nhận diện được và cho phím đi qua khi chưa xác định được ô nhập. Ở ứng dụng phản hồi chậm hoặc ô tuỳ biến, thao tác này có thể khiến dấu không được ghép. Trước khi gửi phím xoá, tKey kiểm tra lại đích nhận. Các kiểm tra không loại trừ hoàn toàn việc đổi cửa sổ giữa lúc gửi phím. Có những ứng dụng không công bố đúng loại ô. Chuyển sang E hoặc thoát tKey khi nhập thông tin nhạy cảm nếu ứng dụng không tương thích.
- Đã kiểm thử lõi với 1,6 triệu phím mô phỏng và so sánh 114 chuỗi Telex mẫu với bản 0.1.0. Đã kiểm tra ô nhập macOS, bộ đếm thay đổi clipboard và lưu lại cài đặt. Chưa chạy trên Windows thực, kiểm tra đăng nhập lại hệ điều hành hay xác nhận đường truyền phím toàn hệ thống trong từng trình duyệt.

## Dựng lại

Thư mục `x-unikey-1.0.4/` giữ bản gốc. Lõi Rust ở `core/`, ứng dụng Win32 bằng Rust ở `windows/` và giao diện SwiftUI ở `macos/`. Bản chạy không liên kết lõi C++ cũ. Tệp `tests/core.cpp` dùng để kiểm thử tương thích qua giao diện C.

Trên Mac có Python 3, Rust qua rustup, Xcode và công cụ dòng lệnh, chạy từ thư mục gốc. Bản này được dựng với Rust 1.99.1. Cargo dùng phiên bản thư viện trong Cargo.lock.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-gnu
cargo fetch --target x86_64-pc-windows-gnu
python3 scripts/test.py
python3 scripts/test.py --sanitize
python3 scripts/macos.py
sh scripts/preview.sh
./build/preview
sh scripts/web-test.sh
./build/web-test
```

Để kiểm thử tốc độ trên macOS, chạy `sh scripts/rapid-test.sh` rồi `./build/rapid-test` khi đang mở một bản tKey ở chế độ V, Telex, tắt gõ tắt và chọn nguồn nhập ABC. Chỉ dùng trên máy thử có quyền phát sự kiện bàn phím. Chương trình tạo một cửa sổ riêng, phát các phím chữ mẫu và Space qua bộ nhận phím hệ thống, so sánh kết quả trong ba ô AppKit và ba ô WebKit cục bộ. Không dùng bàn phím hoặc chuyển cửa sổ khi thử. Chương trình dừng nếu mất tiêu điểm và tạm chờ khi macOS bật chế độ nhập bảo mật. Hai mức nhanh nhất mô phỏng phím kế tiếp được nhấn trước khi nhả phím trước. Khoảng nghỉ 0 ms nghĩa là gửi liên tiếp, thời gian thực tế còn phụ thuộc vào hệ điều hành. Kiểm thử này không gửi tin nhắn hay chạy lệnh trong ứng dụng khác.

Web-test chạy bốn ô nhập WebKit cục bộ, gồm hai ô contenteditable, một textarea và một input. Kiểm thử gửi sự kiện trực tiếp tới WebKit, không đi qua bộ nhận phím toàn hệ thống.

Preview tạo ảnh cho bảy trang, hai trạng thái V/E và chế độ tối trong thư mục `build/`, kiểm thử ô nhập AppKit bằng cấu hình riêng, chỉ kiểm tra bộ đếm thay đổi clipboard và không bật bộ nhận phím hệ thống. Tuỳ chọn sanitize áp dụng cho chương trình kiểm thử C++, các kiểm thử Rust chạy bằng Cargo.

### Dựng trực tiếp trên Windows x64

Cần Python 3, Rust MSVC x64, Visual Studio Build Tools với thành phần **Desktop development with C++** và Windows SDK. Chạy các lệnh sau từ thư mục gốc để kiểm thử và tạo `dist/Windows/tKey.exe` cùng `dist/tKey-Windows-x64.zip`. Lần đầu Cargo cần kết nối mạng để tải thư viện.

```powershell
cargo test --locked
python scripts/windows.py
```

### Dựng Windows x64 trên Mac

Dùng Zig 0.13.0 để liên kết và đóng gói tài nguyên. Đặt Zig trong PATH hoặc đặt biến ZIG trỏ tới tệp thực thi. Chạy các lệnh sau để đóng gói bản Windows, mã nguồn và tạo SHA-256.

```sh
python3 scripts/windows.py
python3 scripts/package.py
```

## Phát hành bản mới

1. Tăng phiên bản trong `Cargo.toml`, đồng bộ `Cargo.lock`, manifest Windows và tăng `CFBundleVersion` trong `scripts/macos.py`. Dựng và kiểm thử lại cả hai hệ điều hành. Tạo gói macOS đã ký Developer ID và công chứng, cài cho tài khoản hiện tại. Đặt tên chính xác như ví dụ dưới đây.
2. Trên máy phát hành, dùng công cụ ký với khoá riêng của dự án trong Keychain. Khoá công khai `core/update.pub` đã được nhúng vào ứng dụng. Khoá riêng không nằm trong repo. Giữ nguyên khoá khi phát hành bản kế tiếp. Nếu mất khoá, các bản cũ không thể xác thực khoá thay thế qua kênh cập nhật này.

```sh
test -x build/tKey-sign || swiftc scripts/sign-update.swift -o build/tKey-sign
version=0.2.12
./build/tKey-sign "dist/$version/tKey-$version-macOS.pkg" "dist/$version/tKey-$version-Windows-x64.zip"
```

3. Tạo GitHub Release với tag `vX.Y.Z` trỏ đúng commit. Đính kèm hai gói, hai tệp `.sig` tương ứng, mã nguồn và bảng SHA-256. Chỉ công khai bản ổn định khi đủ tệp và đánh dấu **Latest**. Việc push commit riêng lẻ không tạo thông báo cập nhật.
4. Chạy `cargo test --locked --lib live_release -- --ignored --nocapture` để kiểm tra tải xuống và chữ ký của cả hai gói từ bản công khai. Lệnh này không cài đặt.

Xem [NOTICE.md](NOTICE.md), [LICENSE](LICENSE) và giấy phép riêng trong mã gốc. Kèm gói mã nguồn tương ứng khi chia sẻ bản chạy.
