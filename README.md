# laravel-rust-study

laravel이 rust로 나와서 학습하려는 목적

[Laravel for Rust](https://laravel.com/rust) 0.1 베타로 만든 학습용 앱입니다. 공식 스타터 앱에 서버 렌더링 테스트 페이지(`/hello`)를 추가했고, 별도 DB 서버가 필요 없도록 SQLite를 사용합니다.

![hello 페이지](docs/hello.png)

## 실행 방법

Rust 1.99 이상과 Node.js가 필요합니다.

```shell
npm install
npm run build                # 첫 화면(/)이 쓰는 프런트 자산 빌드
cargo run -- key:generate    # .env 생성 및 APP_KEY 설정
cargo run -- migrate         # SQLite에 테이블 생성
cargo run                    # http://127.0.0.1:8000
```

`laravel` CLI를 설치했다면 `cargo run --` 대신 `laravel migrate`, `laravel dev`처럼 쓸 수 있습니다.

## 테스트 페이지가 만들어지는 흐름

| 단계 | 파일 | 하는 일 |
| --- | --- | --- |
| 라우트 | `src/routes/web.rs` | `/hello`, `/hello/{name}` 주소를 핸들러에 연결 |
| 핸들러 | `src/http/handlers/hello.rs` | 주소에서 이름을 꺼내 뷰에 데이터 전달 |
| 뷰 | `resources/views/hello.html` | 전달받은 데이터로 HTML 출력 |
| 레이아웃 | `resources/views/layouts/app.html` | 여러 뷰가 함께 쓰는 바깥 틀 |
| 테스트 | `tests/hello.rs` | 페이지 응답과 뷰 데이터를 검증 |

- `/hello`: 기본 이름으로 인사
- `/hello/구니`: 주소에 적은 이름으로 인사

## 자주 쓰는 명령어

```shell
cargo test                   # 테스트 실행
cargo run -- route:list      # 등록된 라우트 목록
cargo run -- list            # 사용 가능한 명령어 전체
```
