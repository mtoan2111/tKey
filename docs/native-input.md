# tKey E10 · Chọn nguồn nhập và bộ gõ tương thích

E10 là bản thử cho Windows 10 trở lên và macOS 13 trở lên. Ứng dụng khay, DLL TSF và app InputMethodKit được build riêng. **Dựng mọi thành phần từ cùng commit [E10 R5](e10-r5.md). IMK hiện dùng build 14.** Trước khi thử hãy đóng các bộ gõ khác và bỏ chọn nguồn nhập E9. Không cài đè bản đang dùng. Ứng dụng khay giữ mã phiên bản 0.3.8 vì chưa phát hành.

## Cách sử dụng

1. Mở ứng dụng khay E10. Nếu chưa cài nguồn nhập E10, bộ gõ tương thích hoạt động như trước.
2. Để thử cơ chế mới, chọn tiếng Việt, Telex hoặc VNI, Unicode dựng sẵn và các tùy chọn mặc định của bộ gõ. Build và cài nguồn nhập cùng kiểu theo mục Windows hoặc macOS bên dưới. Chọn nguồn nhập E10 trong bộ chọn bàn phím của hệ điều hành.
3. Gõ thử trong văn bản trống. Với Telex, gõ từng phím trong `as ees vax chaof banj vieetj`. Kết quả cần thấy là `á ế vã chào bạn việt`. Với VNI, gõ `a1 e61 va4` để kiểm tra ba từ đầu.
4. Nếu ứng dụng không nhận dấu, mở menu biểu tượng tKey ở khay Windows hoặc thanh menu macOS rồi chọn **Luôn dùng bộ gõ tương thích**. Tùy chọn này áp dụng cho toàn bộ ứng dụng trong lúc tKey chạy và được lưu qua lần khởi động sau. Bỏ dấu chọn để cho phép nguồn nhập hệ thống trở lại. Nên chuyển lúc đã gõ xong từ.
5. Để quay về bản cũ, chọn lại US hoặc ABC trước khi thoát ứng dụng khay. Khi thoát, tKey nhả quyền điều phối. Nếu vẫn chọn nguồn nhập E10 thì nguồn này có thể tiếp tục gõ tiếng Việt độc lập. Gỡ đúng nguồn thử nếu không dùng nữa.

## Cách phân quyền

| Trạng thái | Bên xử lý |
|---|---|
| Nguồn E10 phù hợp báo đang hoạt động | TSF trên luồng nhận phím của Windows hoặc InputMethodKit trong phiên macOS |
| Chưa chọn, chưa kích hoạt, hoặc đã đóng nguồn nhập đó | Hook Windows hoặc event tap macOS nếu có quyền |
| Ép tương thích, khác kiểu gõ, bảng mã khác Unicode dựng sẵn hoặc gõ tắt đang bật với từ điển có mục | Ứng dụng khay |
| Tự khôi phục, tự viết hoa, sửa chính tả tự động, đặt dấu kiểu mới, giữ nguyên địa chỉ, phím mở rộng, tắt kiểm tra chính tả hoặc tắt bỏ dấu tự do | Ứng dụng khay |
| Chế độ tiếng Anh | Chặn cả hai nguồn tiếng Việt. Tùy chọn gõ tắt tiếng Anh vẫn theo ứng dụng khay |
| Mac thiếu quyền cho event tap | Nguồn nhập hệ thống được chọn hoạt động độc lập. Chuyển về ABC nếu muốn tắt |

Việc cấp quyền dựa vào tín hiệu kích hoạt và cấu hình. Không thể biết trước mọi ô nhập có thực hiện đúng yêu cầu thay chữ. Nếu nguồn nhập đang hoạt động nhưng ứng dụng từ chối sửa, tKey không phát lại chính phím đó bằng hook. Khi cần, chọn chế độ tương thích cho các lần gõ tiếp theo. E10 chưa có danh sách tự nhận diện từng ứng dụng không tương thích.

`core/route.rs` dùng đối tượng sự kiện Windows có tên theo phiên đăng nhập, kiểu gõ và luồng nhận phím. Trên Mac, hai tiến trình dùng khóa không chờ trên tệp rỗng trong thư mục tạm riêng của người dùng. Hệ điều hành thu hồi các quyền đang giữ khi tiến trình kết thúc. Các tín hiệu này không chứa văn bản, tên ứng dụng hay phím gõ. Khi không xác định được quyền, bên gặp lỗi bỏ qua thao tác sửa.

Trên Windows, nếu đổi sang hook giữa từ trong ô Edit thông thường đã nhận diện, tKey chỉ xét lại một nguyên âm ASCII gần nhất ở đúng ô và cùng lần nhận diện. Dữ liệu này chỉ ở bộ nhớ, được kiểm tra ở phím tiếp theo trong vòng 400 ms. Ô mật khẩu, ô trình duyệt, ô chưa phân loại và trường chỉ đọc không dùng cơ chế này. Khi thay đổi ô hoặc dữ liệu không còn khớp, tKey có thể để nguyên phím dấu. Không giả định mọi ứng dụng đều chuyển được giữa từ.

## Phạm vi

| Thành phần | Đã có | Chưa có |
|---|---|---|
| Thư viện riêng | Telex và VNI, Unicode dựng sẵn, đối chiếu phần vừa gõ, sửa dấu theo con trỏ | Đồng bộ cấu hình với ứng dụng khay, chế độ gõ tắt, bảng mã cũ, chuyển đổi file |
| Windows | DLL COM, hồ sơ riêng theo kiểu gõ, phiên sửa TSF đồng bộ, sửa trực tiếp theo phạm vi | Bộ cài đã ký, xác nhận tương thích mọi ứng dụng và mọi kiến trúc |
| macOS | App nguồn nhập InputMethodKit, controller riêng, thay phần chữ đã xác minh bằng replacementRange | Quản lý preedit dài bằng marked text, gói phân phối đã công chứng |

Nguồn nhập E10 chuyển từng phím chữ hoặc số thích hợp qua lõi. Chữ thường do ứng dụng nhận trực tiếp. Khi cần sửa, mỗi nguồn nhập xác minh lại đích, vùng chọn và nội dung rồi yêu cầu một lần thay trong chính tài liệu đó. Không dùng clipboard, không gửi cặp Backspace và chèn. Không đọc toàn bộ tài liệu. Nếu trước khi sửa thiếu dữ liệu bắt buộc, để ứng dụng nhận phím gốc. Nếu đã giao lệnh ghi, không phát lại, kể cả khi kết quả không rõ. Phím dấu có thể bị mất nếu client từ chối thao tác. Khi ứng dụng sửa bên trong lời gọi cuối, việc ghi đúng vẫn phụ thuộc vào hợp đồng của ứng dụng.

## Windows

Build ứng dụng khay bằng `python scripts/windows.py` hoặc dùng gói Windows E10 đúng kiến trúc. Dùng Rust stable với target MSVC và Visual Studio Build Tools có Desktop development with C++ cùng Windows SDK. Mặc định là Telex x64. Dùng thư mục gốc của repo.

```powershell
python scripts/tsf.py
python scripts/tsf.py --vni
```

Có thể chỉ định `--arch x86` hoặc `--arch arm64` nếu đã có công cụ và target tương ứng. Trên Linux, script dùng Zig và llvm-nm. Kết quả ở `dist/TSF-x64`, `dist/TSF-x86` hoặc `dist/TSF-arm64`. Mỗi DLL phải phù hợp với kiến trúc của ứng dụng nhận văn bản. Build không đăng ký nguồn nhập.

Dùng máy thử được phép thay đổi nguồn nhập. Kiểm tra đường dẫn và nguồn của DLL trước khi đăng ký. Windows yêu cầu đăng ký lớp COM, dịch vụ, hồ sơ ngôn ngữ và danh mục bàn phím. DLL cung cấp DllRegisterServer và DllUnregisterServer cho quy trình này. Phần COM nằm ở phạm vi người dùng. Đăng ký hồ sơ TSF có thể bị từ chối theo quyền hoặc chính sách hệ thống. Khi có lỗi, dừng và kiểm tra kết quả. Không tắt bảo vệ hay sửa thủ công khóa hệ thống. Các lệnh sau minh họa quy trình cho DLL x64 trên Windows x64 trong môi trường cho phép.

```powershell
$dll = (Resolve-Path .\dist\TSF-x64\tKeyE10Telex.dll).Path
regsvr32.exe "$dll"
```

Chỉ khi đăng ký thành công, chọn **tKey E10 Telex** trong bàn phím tiếng Việt trên máy thử. Xác minh hồ sơ đang hoạt động trong từng ứng dụng. Dịch vụ dùng mã phím chữ theo bố cục US. Với VNI, dùng DLL VNI và hàng phím số chính. Không thay thế DLL đang được ứng dụng nạp. Để gỡ, chuyển về bàn phím cũ, đóng phiên sử dụng E10 rồi dùng cùng tài khoản và đúng DLL đã đăng ký.

```powershell
regsvr32.exe /u "$dll"
```

Mã liên quan nằm trong `windows/tsf/Service.cpp`. Tham khảo [đăng ký dịch vụ](https://learn.microsoft.com/en-us/windows/win32/tsf/text-service-registration), [RequestEditSession](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfcontext-requesteditsession) và [ITfRange::SetText](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfrange-settext).

## macOS

Build ứng dụng khay bằng `python3 scripts/macos.py`. Dùng macOS 13 trở lên, Xcode Command Line Tools và Rust 1.89 trở lên. Mặc định script tạo app Universal từ target aarch64-apple-darwin và x86_64-apple-darwin. Thêm `--host-only` để chỉ build cho máy đang chạy.

```sh
python3 scripts/imk.py
python3 scripts/imk.py --vni
```

App trong `dist` có tên **tKey E10 Telex.app** hoặc **tKey E10 VNI.app**. Mặc định ký ad hoc phục vụ phát triển. Không dùng chữ ký này để phân phối. Trên máy thử đã được phép, chép một bản vào `~/Library/Input Methods` nếu chưa có bản cùng tên, thêm nguồn nhập tiếng Việt trong Cài đặt hệ thống và chọn đúng nguồn. Khi nguồn nhập chưa xuất hiện hoặc hệ thống yêu cầu xác nhận, dừng ở bước đó. Không cần cấp quyền Trợ năng cho mã IMK. Ứng dụng khay cần quyền này để chạy bộ gõ tương thích. Sau khi thử, chọn lại nguồn cũ, gỡ E10 khỏi danh sách và dọn đúng app vừa chép.

Mã liên quan nằm trong `macos/imk/main.m`. Tham khảo [InputMethodKit](https://developer.apple.com/documentation/inputmethodkit), [IMKServer](https://developer.apple.com/documentation/inputmethodkit/imkserver) và [IMKInputController](https://developer.apple.com/documentation/inputmethodkit/imkinputcontroller).

## Quy tắc đối chiếu khi phát triển

Mỗi client có một handle do `tk9_new` tạo và `tk9_free` giải phóng. Gọi `tk9_reset` khi đổi tài liệu hoặc hủy phiên. Thư viện trong `native/session.rs` dùng lại engine, method, codec và writing, không liên kết phần cập nhật hoặc hook. Tối đa 14 đơn vị UTF-16 bên trái, một đơn vị bên phải và một chỗ dự phòng. Giới hạn này chỉ dành cho vùng ngữ cảnh. Sau khi gõ `va` nếu ứng dụng thay thành `vi` trong cùng vị trí trước `x`, ưu tiên giữ chữ i. Nếu người dùng đã di chuyển đến một từ cũ để sửa dấu, đọc lại đúng từ ở vị trí mới. Không soạn thảo bằng dữ liệu cá nhân trong khi kiểm tra bản thử.

## E10 R1 · Kiểm tra đăng ký và kích hoạt

Bản thử này giữ nguyên định danh E10 và cơ chế phối hợp với ứng dụng khay. Gỡ bản thử cũ bằng đúng bản đã đăng ký trước khi thử R1. Không ghi đè tệp đã cài.

Trên Windows, bản R1 gộp đăng ký dịch vụ và hồ sơ vào [RegisterProfile](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfinputprocessorprofilemgr-registerprofile), giữ bước đăng ký danh mục riêng và thêm biểu tượng vào DLL. Trình cài đặt có thể gọi hàm xuất TKeyConfigureProfile(BOOL install, const WCHAR **step, HRESULT *rollback) thay cho DllRegisterServer hoặc DllUnregisterServer. Đặt install bằng 1 để đăng ký hoặc 0 để gỡ. Đọc tên bước trước khi giải phóng DLL. Kết quả rollback khác 0 cho biết việc khôi phục chưa hoàn tất. Không tự động nâng quyền, xóa khóa hay thử lặp lại. Khi đăng ký xong cần xác minh lại danh mục, hồ sơ và nguồn đang chọn từ một tiến trình mới.

Trên macOS, R1 dùng CFBundleVersion 11. Sau khi chép app đúng tên vào ~/Library/Input Methods, dùng từng lệnh riêng theo nhu cầu. Mỗi lệnh thay đổi trạng thái chỉ gửi một yêu cầu rồi đọc lại bằng tiến trình mới. Thêm --vni cho VNI.

    python3 scripts/imk_source.py status
    python3 scripts/imk_source.py register
    python3 scripts/imk_source.py enable

Nếu enabled=0, hãy thêm và xác nhận nguồn tKey trong Cài đặt hệ thống → Bàn phím → Nguồn nhập, sau đó kiểm tra lại bằng status. Chỉ sau khi đã bật, chọn nguồn từ menu hoặc dùng python3 scripts/imk_source.py select. Công cụ sẽ từ chối chọn nếu nguồn đang tắt hoặc không thể chọn. Không sửa trực tiếp tùy chọn hệ thống. Mã thoát của status là 0 khi nguồn đã bật và đang chọn, 2 khi không tìm được đúng một nguồn, 3 khi chưa bật, 4 khi không thể chọn, 5 khi đã bật nhưng chưa chọn và 1 khi lỗi. Lệnh register thành công chỉ chứng minh nguồn đã xuất hiện. Vẫn cần kiểm tra nhập văn bản trong ứng dụng đích.

## E10 R2 · Phạm vi triển khai

R2 giữ mã phiên bản khay 0.3.8 và định danh hồ sơ của E10. Dùng đúng bộ tệp cùng bản R2. Không đăng ký chồng các phiên bản.

- macOS dùng IMK build 12. Các lệnh của imk_source.py giữ nguyên. Chỉ khi yêu cầu rõ register, enable hoặc select, công cụ kiểm tra app đã chép, xác minh chữ ký và gọi chính app đó để thay đổi trạng thái. Lệnh status dùng tiến trình riêng. Sau enable có thể chờ tới khoảng 22 giây để hệ thống xác nhận. Không tự cấp quyền. Việc chọn nguồn cần được xác nhận trong ứng dụng đích.
- Trong trình duyệt, khi sửa dấu hoặc đổi hình dạng chữ trong phạm vi tối đa 12 đơn vị UTF-16, khay ưu tiên thay vùng văn bản được Trợ năng xác minh. Trong các ứng dụng ChatGPT, Atlas và Codex đã nhận diện, nếu thiếu đường thay an toàn, giữ phím gốc thay vì xóa trước. Có thể còn nguyên vax trong ô không hỗ trợ. Quy tắc này đã được thay sau 0.3.9: mọi nội dung web dùng đường gửi phím và không còn nhận diện theo tên, xem [nhận diện theo khả năng](capability-detection.md).
- Trên Windows, bộ gõ mở rộng đối chiếu từ hiện tại sang phím đổi hình dạng trong ô Edit được hỗ trợ. Vẫn bỏ qua phím mô phỏng. Tách kết quả gõ thủ công và tự động.
- DllRegisterServer vẫn dùng lớp COM theo tài khoản. DllInstall với tham số machine dành riêng cho trình cài đặt triển khai DLL tin cậy ở thư mục được bảo vệ cho mọi tài khoản. Trình cài đặt chịu trách nhiệm kiểm tra chữ ký, đường dẫn và quyền trước khi gọi. Gỡ bằng đúng DLL, cùng phạm vi. Bản thử không tự chuyển phạm vi và không tự nâng quyền khi RegisterProfile thất bại. Không cài DLL thử chưa ký ở phạm vi máy.

## E10 R4 · Xác minh trước khi chạy

- Đóng bản cũ và dựng lại cả khay lẫn nguồn đang thử. Định danh nguồn E10 không đổi. Khay vẫn báo 0.3.8. Ghi commit, đường dẫn tệp đã nạp, kiến trúc và nguồn thực tế trong ứng dụng đích.
- macOS dùng **IMK build 13**. Chạy `python3 scripts/imk_source.py status` và thêm `--vni` cho VNI. Khi có app, công cụ kiểm tra định danh, build và chữ ký cả khi chỉ đọc trạng thái. Nếu TIS báo đang chọn nhưng thiếu app tại đường dẫn dự kiến, status trả 1. Kiểm tra app đã nạp bằng tiến trình thực tế vì hệ thống có thể vẫn đang chạy bản cũ. Chữ ký hợp lệ chưa xác nhận nguồn đang được dùng.
- Windows dùng đúng DLL cùng kiến trúc. Với tài khoản thử được phép, ghi riêng từng bước cài, gỡ, cài lại, HRESULT và kết quả hoàn tác. Bước VerifyRemoval dừng nếu CLSID còn được liệt kê. Giữ DLL và thông tin COM để chẩn đoán. Không xóa thủ công dịch vụ dùng chung. Mã lỗi Wine và Windows có thể khác nhau.
- Chỉ trình cài đặt tin cậy mới được dùng DllInstall với tham số machine. Nếu dùng regsvr32 cho riêng DllInstall thì phải kết hợp /n với /i:machine để tránh gọi thêm DllRegisterServer. R4 kiểm tra đường dẫn thực dưới Program Files hoặc thư mục hệ thống. Trình cài đặt vẫn phải kiểm tra chữ ký và quyền ghi. Không dùng phạm vi máy cho DLL thử chưa ký.
- TSF và IMK bỏ qua phím chữ lặp từ hệ điều hành, vẫn xử lý Backspace lặp. Kiểm tra cả lặp ngoài game. TSF dùng cùng điều kiện sơ bộ ở hai callback. Sau kiểm tra tài liệu, dịch vụ vẫn có thể từ chối sửa. Nếu chưa xác nhận cuối văn bản và chưa đọc được ký tự phải, không suy ra biên từ. Ghi bố cục thực tế cho `1234[]`, Shift và VNI. Không ép bố cục US.

## E10 R5 · Bàn giao

- Trên macOS, dựng lại khay và IMK. Chỉ dùng **build 14** trong lần thử R5. Các bước xác nhận nguồn đang chạy vẫn như R4. Không ghép với app còn chạy từ build 13.
- Trên Windows, nếu RegisterProfile trả lỗi, kiểm tra bước, HRESULT và rollback. Nếu dịch vụ còn được liệt kê hoặc không kiểm tra được, R5 giữ khóa COM để phục hồi. Dùng đúng DLL và tài khoản sở hữu khi gỡ. Nếu VerifyRemoval không xác nhận được việc gỡ, dừng ở bước đó và ghi cả hai mã. Không xóa thủ công dịch vụ dùng chung.
- Đăng ký toàn máy chỉ dành cho bộ cài tin cậy với DLL đã ký trong Program Files. Kiểm tra cả hai chế độ xem registry và yêu cầu đường dẫn thực khớp đường dẫn đăng ký. Không dùng System32 làm thư mục cài tKey. Kiểm tra ACL và chữ ký vẫn thuộc trách nhiệm bộ cài.
- Để dựng chéo bằng Zig 0.13, cần llvm-nm và llvm-objcopy hoặc bộ llvm-tools-preview của Rust. Công cụ đóng gói dùng bản sao riêng của thư viện unwind cho đúng kiến trúc. Không sửa bộ nhớ đệm Zig. Kiểm tra danh sách xuất so với service.def và DependentLoadFlags sau khi đổi toolchain.
