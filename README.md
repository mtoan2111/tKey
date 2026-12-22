# tKey · Bộ gõ tiếng Việt cho macOS và Windows

**Tải tKey 0.3.10** · [macOS](https://github.com/mtoan2111/tKey/releases/download/v0.3.10/tKey-0.3.10-macOS.pkg) · [Windows x64](https://github.com/mtoan2111/tKey/releases/download/v0.3.10/tKey-0.3.10-Windows-x64.zip) · [Windows ARM64](https://github.com/mtoan2111/tKey/releases/download/v0.3.10/tKey-0.3.10-Windows-arm64.zip) · [Windows x86](https://github.com/mtoan2111/tKey/releases/download/v0.3.10/tKey-0.3.10-Windows-x86.zip) · [Bản mới nhất](https://github.com/mtoan2111/tKey/releases/latest)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/tkey-macos-dark.png">
  <img src="docs/images/tkey-macos-light.png" alt="Màn hình Tổng quan của tKey trên macOS. Chế độ V đang bật, ô Gõ thử chuyển Tieengs Vieetj thành Tiếng Việt." width="100%">
</picture>

tKey mặc định dùng **Telex** và **Unicode**. Nhấn <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Space</kbd> để chuyển giữa **V** (tiếng Việt) và **E** (tiếng Anh).

[Bàn giao kiểm thử E10 R9](docs/e10-r9.md) · [Lịch sử kiểm thử và lỗi cần theo dõi](docs/e10-history.md) · [Lỗi đã biết của 0.3.9 và 0.3.10](docs/known-issues-0.3.9.md)

> **Bản thử E10 dành cho người phát triển** · [Nguồn nhập TSF và InputMethodKit](docs/native-input.md). Khi nguồn E10 phù hợp đã kích hoạt, ứng dụng khay nhường phím cho nguồn này. Chọn **Luôn dùng bộ gõ tương thích** trong menu biểu tượng tKey để quay lại hook. Chỉ ghép các thành phần E10 với nhau. Tính năng chưa nằm trong bản phát hành 0.3.10.

## Cài đặt

### macOS 13 trở lên

1. Mở tệp `.pkg` và làm theo hướng dẫn. Bộ cài dùng chung cho Apple Silicon và Intel. Sau khi cài, mở `~/Applications/tKey.app`.
2. Trong tKey, bấm **Mở Trợ năng**. Bật tKey trong **Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Trợ năng**, rồi quay lại bấm **Kiểm tra lại**.
3. Chọn nguồn nhập **ABC** hoặc **U.S.** và tắt các bộ gõ tiếng Việt khác, kể cả Telex tích hợp của macOS.

### Windows

1. Chọn **x64** cho hầu hết máy Intel hoặc AMD, **ARM64** cho Windows trên ARM, hoặc **x86** cho Windows 32 bit.
2. Giải nén toàn bộ tệp ZIP vào thư mục bạn muốn giữ tKey, rồi mở `tKey.exe`.
3. Chọn bàn phím **ENG US** và tắt các bộ gõ tiếng Việt khác.

## Gõ thử

1. Mở **Tổng quan** và chọn **V**.
2. Trong **Gõ thử**, bấm **Xoá** rồi nhập `Tieengs Vieetj` vào ô bên trái. Ô **Kết quả** sẽ hiện **Tiếng Việt**.
3. Mở TextEdit hoặc Notepad và gõ lại để kiểm tra tKey trong ứng dụng khác.

Để dùng phím số đặt dấu, vào **Cách gõ** và chọn **VNI**.

| Muốn gõ | Telex | VNI |
| --- | --- | --- |
| Tiếng Việt | `Tieengs Vieetj` | `Tie6ng1 Vie6t5` |
| á, à, ả, ã, ạ | `as`, `af`, `ar`, `ax`, `aj` | `a1`, `a2`, `a3`, `a4`, `a5` |
| ă, â, ê, ô | `aw`, `aa`, `ee`, `oo` | `a8`, `a6`, `e6`, `o6` |
| ơ, ư, đ | `ow`, `uw`, `dd` | `o7`, `u7`, `d9` |

Bạn có thể **sửa dấu mà không cần gõ lại cả từ**. Thử gõ `ddang`, nhấn Space rồi Backspace để xoá khoảng trắng. Gõ thêm `s` để đổi **đang** thành **đáng**.

**Sửa dấu tại con trỏ** hoạt động mặc định với Unicode dựng sẵn trong ô nhập hỗ trợ. Nhấp chuột hoặc dùng phím mũi tên để đặt con trỏ ngay sau từ cần sửa, không bôi đen. Nhấn phím dấu ngay sau đó. Ví dụ với Telex, đặt con trỏ sau `va` rồi nhấn `x` để được `vã`, hoặc sau `vá` rồi nhấn `f` để được `và`. Với VNI, nhấn `1` sau `đang` để được `đáng`.

tKey chỉ kiểm tra ngữ cảnh ngắn sát con trỏ khi cần đặt dấu. Nếu từ không hợp lệ, con trỏ nằm giữa từ, ô không cung cấp vị trí hoặc văn bản đáng tin cậy, phím gốc được giữ nguyên. Tính năng này không áp dụng cho ô mật khẩu hoặc thanh địa chỉ được nhận diện. Trên Windows, ô Edit cũ thiếu TextPattern chỉ hỗ trợ tối đa 14 đơn vị UTF-16 tính từ đầu văn bản hoặc đầu dòng có ngắt dòng thật. Một số từ như `ban` cũng có thể là tiếng Anh. Nếu muốn nối thêm `s` ngay sau khi di chuyển, hãy chuyển sang chế độ tiếng Anh.

Với **Telex**, gõ `w` để được **ư**, `][` để được **ươ**. Gõ `ww`, `[[` hoặc `]]` để lấy lại `w`, `[` hoặc `]`. Nếu thường xuyên dùng các phím này khi viết mã, chọn **Cách gõ → Simple Telex**.

## Tuỳ chỉnh theo cách gõ

Trong cửa sổ tKey, nhấn **⌘ F** trên Mac hoặc **Ctrl + F** trên Windows để tìm cài đặt. Bạn có thể gõ không dấu, chẳng hạn `go tat`.

| Bạn muốn | Cách làm |
| --- | --- |
| Đổi phím chuyển Việt / Anh | Vào **Phím tắt → Chuyển Việt / Anh**. Nếu chọn **Ctrl + Shift**, nhấn rồi thả cả hai phím để chuyển. |
| Tắt âm báo khi đổi chế độ | Vào **Chung**, tắt **Âm thanh khi chuyển Việt / Anh**. |
| Gõ **hoà** thay cho **hòa** | Vào **Cách gõ**, bật **Đặt dấu kiểu mới**. |
| Viết hoa đầu câu | Vào **Gõ tắt và sửa lỗi → Tự sửa lỗi**, bật **Viết hoa chữ đầu câu**. Gõ dấu chấm rồi khoảng trắng để viết hoa chữ tiếp theo. |
| Giữ nguyên phím khi nhập địa chỉ web | Vào **Ứng dụng → Tương thích**, tắt **Tiếng Việt trên thanh địa chỉ**. |
| Đổi giao diện sáng hoặc tối | Vào **Chung → Màu giao diện** để chọn màu hoặc dùng giao diện hệ thống. |
| Tự mở tKey khi đăng nhập | Vào **Chung**, bật **Khởi động cùng macOS** hoặc **Khởi động cùng Windows**. |

### Gõ tắt

1. Vào **Gõ tắt và sửa lỗi → Gõ tắt của bạn**.
2. Nhập `tp` vào ô **Viết tắt** và `Thành phố` vào ô **Nội dung thay thế** rồi bấm **Thêm** hoặc **Lưu**.
3. Trong **Gõ tắt và sửa lỗi → Kích hoạt bằng phím**, chọn một phím rồi thử gõ `tp` trong ứng dụng soạn thảo.

| Phím | Khi khớp `tp` |
| --- | --- |
| **Space** (mặc định) | Chèn **Thành phố** và một dấu cách. |
| **Enter** | Chèn **Thành phố**. Nhấn Enter lần nữa để xuống dòng hoặc gửi tin. |
| **Shift** | Nhấn rồi thả riêng Shift trái hoặc phải để chèn **Thành phố**. Tổ hợp như Shift+A vẫn hoạt động bình thường. |

Khi không khớp, phím vẫn có tác dụng bình thường. Đặc biệt, **Enter có thể gửi tin nhắn nếu mã không khớp**. Tuỳ chọn **Gõ tắt trước dấu câu** hoạt động độc lập với phím đã chọn.

Nội dung gõ tắt được phép dài tối đa 255 đơn vị UTF-16 sau khi chuyển mã. Nếu đổi bảng mã khiến một mục vượt giới hạn, tKey giữ lại nội dung và đánh dấu **Tạm ngừng**. Đổi lại bảng mã phù hợp hoặc rút ngắn mục để dùng lại.

Gõ tắt mặc định chạy ở cả chế độ V và E khi được bật. Trong **Gõ tắt và sửa lỗi → Gõ tắt của bạn**, bạn có thể tắt gõ tắt ở chế độ Anh, phân biệt chữ hoa và chữ thường hoặc cho phép gõ tắt trước dấu câu.

**Tự dán vào ô mật khẩu web**

Bật **Gõ tắt và sửa lỗi → Sao chép gõ tắt để tự dán** (mặc định tắt). Xem danh sách ở **Gõ tắt của bạn**. Trên Windows, chọn một dòng rồi bấm **Sao chép**. Trên macOS, bấm **Sao chép** ở dòng cần dùng. Khi thấy **Đã chép**, chuyển về ô web và nhấn **Ctrl+V** hoặc **⌘V** nếu trang cho phép dán.

tKey chỉ sao chép nội dung thay thế Unicode, không kèm mã hay dấu cách. Ô mật khẩu vẫn được bảo vệ. **Không lưu mật khẩu thật trong danh sách gõ tắt.** Từ điển lưu ở dạng văn bản thường. Clipboard có thể được lưu lịch sử hoặc đồng bộ giữa các thiết bị. Tắt tuỳ chọn sẽ ẩn nút sao chép, nội dung đã chép vẫn còn trong clipboard.

### Tự sửa chính tả

Bật **Gõ tắt và sửa lỗi → Tự sửa lỗi → Tự sửa lỗi gõ** để sửa lỗi phổ biến trong cả hai chế độ V và E. Ví dụ, gõ `teh` rồi nhấn Space, tKey sẽ đổi thành **the**. Nhấn **Backspace** ngay sau đó để lấy lại `teh`.

- **Thêm quy tắc riêng** bằng cách nhập `ko` vào ô **Khi gõ**, nhấn Tab, nhập `không` rồi nhấn Enter. Con trỏ trở về ô đầu tiên để bạn nhập tiếp. Lưu quy tắc sẽ bật tự sửa.
- **Dùng từ điển** bằng cách tìm từ gốc hoặc từ thay thế trong **Từ điển**. Bạn có thể bật hoặc tắt từng mục có sẵn, sửa nội dung thay thế bằng biểu tượng bút chì trên Mac, hoặc bấm **Khôi phục từ điển mặc định** để đưa các mục có sẵn về bản gốc. Quy tắc riêng của bạn được giữ nguyên.

### Đặt Việt / Anh cho từng ứng dụng

Vào **Ứng dụng**, bấm **Thêm ứng dụng**, rồi bấm vào nhãn chế độ của từng ứng dụng để chọn. Menu chia hai nhóm: **Ngôn ngữ** (Tiếng Việt, Tiếng Anh, Theo tKey) và **Game** (Game Auto, Game Enter, Game T).

- **Tiếng Việt** hoặc **Tiếng Anh**: tKey chuyển sang chế độ đó mỗi khi bạn vào ứng dụng. Phím tắt vẫn đổi được, cho đến khi bạn rời ứng dụng.
- **Theo tKey**: dùng chế độ chung, giống mọi ứng dụng không có trong danh sách.

Ứng dụng mới thêm được đặt ngược với chế độ chung hiện tại. Bấm **×** cạnh một ứng dụng để gỡ. Trên Windows, bạn cũng có thể chọn dòng rồi dùng phím ← → hay Space để đổi chế độ, Delete để gỡ; tKey nhận diện theo tên tệp `.exe`.

Nếu muốn tKey nhớ lần chọn **V** hoặc **E** gần nhất ở những ứng dụng không đặt sẵn, bật **Ghi nhớ Việt / Anh theo ứng dụng** rồi dùng phím tắt để chọn chế độ trong từng ứng dụng.

Danh sách từ bản trước được chuyển sang tự động: ứng dụng bị loại trừ thành **Tiếng Anh**; danh sách "chỉ bật" thành **Tiếng Việt**, còn chế độ chung chuyển sang tiếng Anh.

### Game Mode • E10 R6

Trong **Ứng dụng**, thêm ứng dụng chạy trận đấu. Chọn một trong ba cách sau.

- **Game Enter** mở chat bằng Enter hoặc Shift+Enter. Với Liên Minh Huyền Thoại trên Windows, hãy thêm chính `League of Legends.exe` khi đang ở phòng tập. tKey chọn sẵn Game Enter khi bạn thêm mới tệp này. Tránh chọn trình khởi động Riot hay LeagueClient.
- **Game T** mở chat bằng phím T riêng.
- **Game Auto** chỉ gõ khi nhận diện được ô văn bản có thể sửa qua UI Automation hoặc Accessibility. Chế độ này có thể bỏ qua ô chat do game tự vẽ.

Trong Game Enter và Game T, nhấn Enter hoặc Esc để trở về điều khiển. Ở hai chế độ này, tKey chuyển lần nhấn đầu và lần nhả cho game, chặn phím mở hoặc đóng lặp do giữ lâu. Đổi ứng dụng sẽ xóa trạng thái chat. Nếu game từ chối mở chat, tự đóng chat hoặc đóng bằng chuột, hãy nhấn Esc để đồng bộ lại. Khi chơi, tKey bỏ qua gõ dấu và gõ tắt. Khi chat, tKey dùng kiểu gõ đã chọn và ưu tiên nguồn nhập E10 nếu tương thích.

Trên Windows, tKey tự nhận game khi bạn chưa đặt chế độ cho ứng dụng đó. Liên Minh Huyền Thoại dùng sẵn Game Enter. Với ứng dụng khác, tKey đọc trạng thái bộ gõ mà cửa sổ báo cho Windows: game thường tắt bộ gõ khi đang điều khiển và bật lại khi mở ô chat. Ứng dụng nào đã được thấy cả hai trạng thái trong cùng một cửa sổ thì được ghi nhớ, và từ đó tKey chỉ gõ dấu khi ứng dụng báo đang nhận chữ. Vì vậy ở lần chơi đầu tiên, phím điều khiển chỉ đúng sau khi bạn mở chat một lần. Cửa sổ luôn báo tắt, như phiên Remote Desktop, không bị coi là game. Chế độ bạn chọn trong **Ứng dụng** luôn được ưu tiên: nếu tKey nhận nhầm, hãy thêm ứng dụng đó và chọn **Theo tKey**, **Tiếng Việt** hoặc **Tiếng Anh**.

Trên Windows, sau Esc trong Game Auto, tKey chờ ô chat cũ đóng. Nếu game vẫn báo ô cũ có thể sửa, hãy mở lại chat bằng Enter hoặc nhấp vào ô mới để bộ gõ kiểm tra lại.

Game Mode hoạt động qua ứng dụng khay tKey đang chạy. Chỉ riêng việc chạy toàn màn hình không kích hoạt Game Mode. Game có thể từ chối văn bản do bộ gõ gửi, hoặc không cung cấp đủ thông tin để tKey sửa chữ an toàn. Thử ở phòng tập trước. Để tắt, chọn lại **Theo tKey**, **Tiếng Việt**, **Tiếng Anh** hoặc gỡ ứng dụng khỏi danh sách.

### Chuyển văn bản cũ sang Unicode

Trong **Cách gõ → Chuyển mã văn bản…**, chọn bảng mã gốc ở **Từ** và **Unicode** ở **Sang**. Chọn **Chuyển tệp…** để lưu thành tệp mới. Nếu bạn chuyển nội dung vừa sao chép, kết quả sẽ thay thế nội dung trong clipboard.

Khi chuyển sang TCVN3 rồi chuyển ngược về Unicode, một số chữ hoa có dấu có thể trở thành chữ thường do dùng chung mã. Hãy giữ bản Unicode gốc.

## Khi gặp sự cố

| Hiện tượng | Cách xử lý |
| --- | --- |
| Gõ thử được nhưng ứng dụng khác không nhận dấu | Kiểm tra **V** và chế độ của ứng dụng đó trong **Ứng dụng**. Trên Mac, kiểm tra quyền **Trợ năng** cho đúng bản tKey đang chạy rồi thoát và mở lại. |
| Chữ bị lặp hoặc dấu nhảy sai | Kiểm tra nguồn nhập và chỉ để một bộ gõ tiếng Việt hoạt động. |
| Gõ qua Remote Desktop toàn màn hình, máy bên kia không có dấu | Gõ tiếp một đến hai giây. tKey nhận ra chương trình đang chiếm bàn phím, tự đứng lên trước và ghi nhớ cho những lần sau. |
| Không gõ được trong game trên Windows | Nếu game chạy với quyền quản trị, thử bật **Ứng dụng → Tương thích → Chạy với quyền quản trị** và xác nhận khi Windows hỏi. Tắt lại sau khi chơi. Một số game có thể không nhận chữ do bộ gõ gửi. |

## Cập nhật

Vào **Chung** để xem phiên bản và kiểm tra cập nhật. Khi thấy **Cài bản mới**, bấm để xác nhận. Trên Windows, hãy tắt quyền quản trị của tKey trước khi cập nhật.

Nếu không mở được trang **Chung**, thoát tKey từ thanh menu hoặc khay hệ thống rồi cài lại từ [GitHub Releases](https://github.com/mtoan2111/tKey/releases/latest).

## Privacy policy

tKey xử lý phím trên máy, không lưu lịch sử gõ ra đĩa hay gửi nội dung gõ lên mạng. Cài đặt, từ gõ tắt và quy tắc riêng được lưu trên máy.

Khi kiểm tra và tải bản cập nhật, tKey kết nối đến GitHub. GitHub có thể nhận địa chỉ IP và phiên bản tKey trong yêu cầu. Bạn có thể tắt **Tự kiểm tra mỗi ngày** và **Tải sẵn bản mới** trong **Chung → Cập nhật**. Cả hai tùy chọn mặc định bật. Xem [chính sách quyền riêng tư của GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

## Code signing policy

Bản Windows 0.3.10 trên GitHub Releases chưa có chữ ký Authenticode. Tệp `.sig` dùng để tKey xác thực gói cập nhật bằng Ed25519.

Dự án đang chuẩn bị đăng ký [SignPath Foundation](https://signpath.org/) cho các bản Windows sau. Người duy trì [mtoan2111](https://github.com/mtoan2111) chịu trách nhiệm rà soát mã và phê duyệt từng yêu cầu ký. Xem [chính sách quyền riêng tư](#privacy-policy).

---

tKey kế thừa quy tắc gõ của X-UniKey 1.0.4 do Phạm Kim Long và nhóm UniKey phát triển. [Giấy phép GPL v2 trở lên](LICENSE) · [Bản quyền](NOTICE.md) · [Hướng dẫn cho lập trình viên](docs/DEVELOPMENT.md)
