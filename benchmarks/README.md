# Đo tKey

Ba phép đo theo cách của [Funput/benchmarks](https://github.com/Funput/Funput/tree/main/benchmarks) (MIT). Mã ở [`tests/bench.rs`](../tests/bench.rs), chỉ chạy khi gọi:

```sh
cargo test --release --locked --test bench -- --ignored --nocapture --test-threads=1
```

Mặc định dùng `sample.txt` và `english.txt` trong thư mục này (danh sách nhỏ tự soạn). Muốn đo trên danh sách lớn, tải hai tệp sau vào `.corpus/` (không commit) rồi trỏ biến môi trường tới:

| Tệp | Nguồn | Biến |
|---|---|---|
| `Viet74K.txt` | [duyet/vietnamese-wordlist](https://github.com/duyet/vietnamese-wordlist), GPL-2.0 | `TKEY_CORPUS` |
| `en.tsv` | [Funput, lexicon tiếng Anh](https://github.com/Funput/Funput/tree/main/crates/funput-suggestions/data/lexicon) | `TKEY_ENGLISH` |

Các từ gõ sai được ghi ra `.corpus/missed-*.tsv` và `.corpus/english-*.tsv` (từ, phím đã gõ, kết quả).

## Kết quả

tKey 0.3.5 cộng bản sửa âm tiết, ngày 17/12/2026. Cột và dòng Funput là số **họ công bố**, không chạy lại ở đây. Phần âm tiết và tiếng Anh chạy trên Windows 10 và trên Apple M1 Pro cho cùng con số.

### Tốc độ (Telex, cùng đoạn văn)

| | tKey, PC Windows 10 | tKey, Apple M1 Pro | Funput engine, Apple M |
|---|---:|---:|---:|
| Thời gian mỗi phím | ~58 ns | ~77 ns | ~110 ns |
| Cấp phát heap mỗi phím | 0 | 0 | ~1 |
| `size_of::<Engine>` | 2656 byte | 2656 byte | 216 byte |

Số trên M1 Pro (macOS 15.7, rustc 1.99.1) đo lúc máy đang bận việc khác. Funput không nói rõ chip nào và không được chạy lại, nên so tốc độ chỉ để tham khảo. Số này không gồm hook bàn phím của hệ điều hành và phần ứng dụng vẽ chữ.

### Gõ lại âm tiết tiếng Việt (Viet74K)

Mỗi âm tiết được đổi ra phím rồi gõ lại. Đúng một trong hai kiểu đặt dấu (`hòa`, `hoà`) là tính đúng. Telex và VNI cho kết quả bằng nhau trên tập chuẩn.

| Tập | Số âm tiết | Dấu ngay sau nguyên âm | Dấu ở cuối |
|---|---:|---:|---:|
| Âm tiết chuẩn | 8.922 | 100% | 99,98% |
| Mọi từ không chứa f, j, w, z, Telex | 10.042 | 95,45% | 95,22% |
| Funput công bố, Telex | 8.974 | 99,99% | không đo |

Bộ lọc "âm tiết chuẩn" viết riêng theo bảng âm đầu và vần nên không trùng khít bộ lọc của Funput. Tập không lọc có cả từ ngoại lai và viết tắt. Hai từ còn sai khi gõ dấu ở cuối là `Dýn` và `Rỵn`. `Đắk`, `Lắk` nằm ngoài tập chuẩn, được kiểm trong `tests/typing.rs`.

### Mọi âm tiết đúng luật chính tả (sinh tự động)

Test `generated` ghép mọi âm đầu, vần và thanh mà chính tả cho phép, nhiều tổ hợp trong đó không phải từ có thật. Nó bắt được vần mà engine từ chối dù từ điển không có.

| | Số âm tiết | Đúng |
|---|---:|---:|
| Telex và VNI, cả hai thứ tự gõ dấu | 17.150 | 100% |

### Từ tiếng Anh gõ bằng Telex (25.979 từ, mỗi từ kèm dấu cách)

| Cấu hình | Từ bị sai | Tỷ lệ |
|---|---:|---:|
| tKey, "Tự khôi phục" tắt (**mặc định**) | 7.691 | 29,60% |
| tKey, "Tự khôi phục" bật | 698 | 2,69% |
| Funput, khôi phục khi hết từ | 1.157 | 4,45% |
| Funput, khôi phục ngay khi đang gõ | 509 | 1,96% |

Số của Funput lấy từ `results/english-coverage.txt` của họ. Cho `k` nhận dấu trước mọi nguyên âm làm thêm 7 từ bị sai khi tắt khôi phục (`kaiser`, `kangaroo`, `karate`, `karma`, `kayak`, `kosher`, `kw`), còn 2 từ khi bật (`karma`, `kw`).
