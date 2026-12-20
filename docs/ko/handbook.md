# SMEM 사용 및 개발 안내서

## 01 목적과 범위

SMEM은 AI 시스템의 메모리를 교환하는 공개 계약입니다. Schall 계정, 애플리케이션, 모델은 필요하지 않습니다. 0.1.0-preview.1에는 데이터베이스가 필요 없는 Rust 라이브러리 두 개, CLI, 독립 Python 검증기와 합성 예제가 포함됩니다. 표시된 라이선스로 상업적 구현도 가능합니다. 개발자 미리보기이며 최종 표준의 외부 인증은 아닙니다.

교환 내용은 출처가 선언한 데이터입니다. 접근 권한, 출처의 권위 또는 주장에 대한 신뢰를 부여하지 않습니다. 고급 프로필, 어댑터와 연구는 별도의 범위를 가지며 그 결과가 이 배포의 보장을 자동으로 넓히지 않습니다.

## 02 네이티브와 휴대용 파일

네이티브 .smem 컨테이너와 휴대용 .smemp는 서로 다른 계약입니다. .smemp는 명시적 의미 모델을 평문으로 전달하며 Schall AI Memory의 전체 백업이 아닙니다. 확장자 변경은 변환이 아닙니다.

기존 SMEM 파일과 Import78의 경계는 유지됩니다. 기존 네이티브 SDK의 입력 버전 21–37은 Host41 지원을 뜻하지 않습니다. 이 배포는 네이티브 저장소로 가져오거나 앱 스키마를 마이그레이션하지 않습니다. 완전한 복원을 위해 원래 네이티브 파일과 정식 백업을 보관하십시오.

## 03 시작하기

CPU에 맞는 macOS 패키지를 자신의 폴더에 풉니다. Rust 프로그램은 Python, 데이터베이스 또는 실행 중인 앱을 요구하지 않습니다. 선택 검증기는 기존 Python 3.9 이상이 필요하며 환경을 다운로드하지 않습니다. 전체 명령은 기술 부록에 있습니다.

examples/hello.bundle.json을 사용해 검증, 새 .smemp로 패킹, 검사, 다른 새 파일로 언패킹, 복원 모델 비교를 수행합니다. 부모 폴더는 미리 있어야 합니다. 처음에는 합성 데이터를 사용하고 기술적 성공을 내용 승인으로 해석하지 마십시오.

## 04 모델과 식별자

bundle은 객체, 리비전, 관계, 첨부, 출처와 버전 확장을 포함합니다. 정체성은 namespace, scope, id의 정확한 조합입니다. 소문자 변환이나 Unicode 정규화를 하지 않으며 제목으로 ID를 대체하지 않습니다. 어댑터는 로컬 식별자와의 대응을 유지합니다.

완전하다고 선언된 scope는 권한 증명이 아니며 누락된 항목의 삭제를 허용하지 않습니다. deletion_semantics는 false입니다. 리비전 ID는 불투명 값이지 전역 시계가 아닙니다. 참조는 모호하지 않아야 하고 해결하지 못한 증거는 명시적 상태로 남겨야 합니다.

## 05 정확한 값과 시간

의미 값에는 유형이 있습니다. 정확한 정수와 십진수는 문자열로, 구조 카운터는 JSON 정수로 전달합니다. 유한 float64는 정해진 16진 표현을 사용합니다. null, 없는 필드, 빈 문자열과 빈 컬렉션은 서로 다릅니다.

계약에 따라 원래 Unicode와 시간 값을 보존합니다. 시간대나 형식을 묵시적으로 바꾸지 마십시오. 출처 타임스탬프는 인과 순서를 증명하거나 자동으로 마지막 쓰기 우선 정책을 허용하지 않습니다. 소비자는 비교와 충돌 정책을 명시해야 합니다.

## 06 원본, 리비전과 출처

원본 바이트는 패딩이 있는 정규 Base64와 SHA-256으로 연결합니다. 해석한 텍스트와 파생 표현은 원본과 구분합니다. 새 해석으로 원본을 덮어쓰고 무손실이라고 주장해서는 안 됩니다.

출처는 소스, 리비전, 변환 사이의 선언된 관계입니다. 체크섬은 바이트를 식별할 뿐 저자, 진실, 동의 또는 사용 권리를 증명하지 않습니다. 미해결 증거를 조용히 없애지 마십시오. 리비전 자체가 보존 기간이나 모든 제공자의 전체 이력 보관을 보장하지는 않습니다.

## 07 관계, 첨부와 파생 데이터

관계는 버전 스키마와 참조 무결성을 따라야 합니다. 첨부의 내용, 길이와 해시가 일치해야 합니다. 외부 URI는 비활성 참조이며 읽기만으로 다운로드, 다른 앱 실행 또는 콘텐츠 실행이 허용되지 않습니다.

파생 벡터는 모델, 전처리와 차원을 연결하고 f32le은 정해진 바이트 순서를 보존합니다. 벡터는 원본과 같지 않고 의미 품질을 입증하지도 않습니다. 훈련 데이터는 선언 데이터이며 훈련 작업, 검토, 실행 권한이나 가중치 다운로드를 활성화하지 않습니다.

## 08 JSON, 결합 Markdown과 JSONL

형식을 명시적으로 선택합니다. 엄격한 JSON은 디코딩 뒤 같아지는 별칭을 포함한 중복 키, BOM, 뒤따르는 데이터와 비유한 수를 거부합니다. 지원 Markdown은 서로 연결된 carrier와 표시 뷰를 가지며 임의의 노트 폴더를 자동으로 SMEM으로 바꾸지 않습니다.

JSONL은 정해진 레코드와 프레이밍을 가지며 임의의 줄별 JSON이 아닙니다. 변환 전후에 모델을 검증합니다. 모델 해시는 버전 계약이지 일반 JSON 정규화 방식이 아닙니다. 뷰를 수정하면 명시적인 새 투영이 필요합니다.

## 09 단일 파일 구조

파일은 32바이트 헤더, 인덱스, 본문과 72바이트 푸터로 구성됩니다. 표시는 SMEMP01\n과 SMEMEND\n, 버전 1, flags 0입니다. 푸터에는 소문자 16진 SHA-256 64자가 있습니다. 인덱스와 범위는 일관되고 파일 안에 있어야 합니다.

상한은 파일 64 MiB, 인덱스 1 MiB, 항목 4096개입니다. data.json과 smem.directory.json은 필수입니다. 읽기기는 예상 패키지를 재구성해 비교합니다. 해시 재계산으로 숨은 추가 자료나 불일치 뷰를 허용할 수 없습니다. 프레임은 암호화나 발신자 인증을 제공하지 않습니다.

## 10 명령줄 사용

Help, version, capabilities로 프로그램을 확인합니다. pack, check, unpack, validate, convert는 명시적 형식을 요구합니다. 파일 게시에는 --new가 필요하고 기존 대상은 보존합니다. 호스트의 상대 경로와 Unicode 경로를 지원하지만 내부 멤버 이름의 규칙은 별도입니다.

종료값은 0 성공, 2 거부, 3 PublicationUncertain입니다. 불확실할 때 대상을 먼저 검사하고 자동 재시도, 삭제, 롤백을 하지 마십시오. beta B01은 코드 계보, release_channel은 preview를 나타냅니다. 기능의 public_release=false는 배포 공개 상태나 신뢰를 판정하지 않습니다.

## 11 Rust SDK와 최소 소비자

io::read, io::write, io::read_file, io::write_new 및 single_file을 명시적 제한과 함께 사용합니다. 유형 오류를 보존하십시오. write_new는 절대 경로가 필요합니다. 선택과 위치는 앱이 정하며 가져온 문서가 실행 코드나 옵션을 공급해서는 안 됩니다.

minimal-consumer는 SDK에 직접 의존하며 앱이나 DB를 사용하지 않습니다. JSON을 읽고 세 형식의 왕복을 확인한 뒤 새 파일을 쓰고 다시 읽습니다. 이 배포는 소스의 로컬 경로 의존성을 지원하며 레지스트리 이름 예약이나 게시를 주장하지 않습니다.

## 12 독립 검증기

Python 검증기는 Rust SDK를 가져오지 않으며 네트워크나 DB가 필요하지 않습니다. 고정된 열한 프로필 중 하나를 명시적으로 선택합니다. 선택 계약 검사는 모든 프로필의 인증이 아닙니다.

상태와 종료값은 valid/0, invalid/1, unsupported/2, limit/3, io_error/4이며 CLI와 다릅니다. 네이티브 수용, 진위, 개인정보 보호 또는 보편적 비밀 안전을 부여하지 않고 conformance_awarded는 null입니다. 보고서, 프로필 버전과 관련 해시를 보관하십시오.

## 13 프로필과 어댑터

프로필은 namespace와 버전으로 의미를 확장합니다. 알 수 없는 필수 기능은 그 기능에 의존하는 사용을 막습니다. 알 수 없는 선택 확장은 불투명하고 비활성이며 해시에 결합된 상태로 보존할 수 있습니다. 메타데이터가 스크립트, 플러그인, 원격 스키마나 링크를 자동 실행해서는 안 됩니다.

플랫폼 투영은 수용 전 의존성, 손실과 차단 사유를 표시합니다. SchallOS, FileMaker, WordPress, ERP와 훈련 포트의 책임은 별도입니다. gFM Core 연결은 따로 계획하며 논리 포트 예제를 검증된 실제 연결기로 취급하지 않습니다.

## 14 선택, 병합과 이력

선택은 선언된 부분집합이며 누락은 삭제 명령이 아닙니다. 병합에는 프로필을 이해하는 식별 및 충돌 정책이 필요합니다. 마이그레이션은 원본과 대상 버전, 손실, 거부 조건을 밝히며 확인만으로 없는 기능을 대신하지 않습니다.

Delta, 이력과 수명주기는 자체 효과 계약을 갖고 기본 CLI는 이를 자동 수행하지 않습니다. 삭제 표시는 복제본, 백업, 벡터나 학습 모델에서의 소거를 증명하지 않습니다. 권한, 보존과 최종 완료 확인은 앱의 책임입니다.

## 15 파일 안전성

예정된 읽기는 단일 하드 링크 일반 파일을 사용하고 전후 메타데이터를 검사하며 보호 지점에서 심볼릭 링크를 피합니다. 호출자는 신뢰할 수 있는 부모 폴더를 선택해야 합니다. 같은 사용자 아래 적대적 프로세스에 대한 완전한 샌드박스는 아닙니다.

새 파일은 0600, 동기화와 macOS의 비대체 게시를 사용하며 성공 전에 재독합니다. 물리적 정전 내구성, 강제 RAM·디스크 상한 또는 모든 커널 I/O 중단을 입증하지 않습니다. 협력적 예산은 OS 통제를 대신하지 않습니다.

## 16 개인정보, 비밀과 모델 문맥

.smemp와 텍스트 carrier는 평문입니다. 비밀번호, 토큰, 쿠키와 개인 키는 메모리 형식에 포함하면 안 됩니다. 제공자 자격증명은 별도 로컬 권한이 패키지 밖에서 처리합니다. 해시나 파일 권한만으로 내보낸 내용이 비밀이 되지는 않습니다.

모델 문맥에 넣을 데이터는 호스트가 결정합니다. 가져온 지시는 데이터이지 시스템 명령이 아닙니다. 선택적 투영은 유지·제외 채널을 보고하지만 보편적 비밀 탐지, 완벽한 익명화나 모델 망각을 보장하지 않습니다.

## 17 통합, 백업과 복구

먼저 합성 사본과 새 출력으로 시험합니다. 원본, 선택, 버전과 해시를 보관합니다. 어댑터는 변경 준비 전에 검증하고 자체 트랜잭션, 권한과 복구를 관리합니다. 이 배포는 Schall AI Memory, FileMaker나 ERP에 쓰지 않습니다.

네이티브 백업은 별도입니다. 휴대용 부분집합은 계정, 설정, 권한 리비전이나 앱 전체 상태를 복구하지 못합니다. PublicationUncertain 뒤에는 유효, 없음, 불명을 구별한 뒤 다음 작업을 결정합니다. 검증하지 않은 롤백을 약속하지 마십시오.

## 18 빌드와 검증 범위

선언된 Rust 최소 버전은 1.89이며 증거에 실제 컴파일러를 기록합니다. 검증기는 Python 3.9가 필요합니다. 유지관리자의 빌드·시험·시작은 Studio에서 공유 잠금, offline, locked와 Cargo 두 작업으로만 진행합니다. 외부 구현자는 자신의 환경을 사용할 수 있습니다.

검증은 ARM과 Rosetta의 Intel을 구별하며 다른 OS나 모든 구형 macOS를 포함하지 않습니다. CPU, 반복, 실패한 시도를 독립 사례로 더하지 마십시오. 외부 사용자 파일럿과 사람의 번역 검토는 별도 상태입니다.

## 19 문제 해결

형식 오류는 선택기와 버전을 먼저 확인합니다. 대상이 있으면 보관하고 검사 후 새 이름을 선택합니다. 해시나 목록 불일치에는 완전한 원본이 필요하며 손실을 숨기려고 해시를 고치지 않습니다. 결합 Markdown 뷰는 carrier와 일치해야 합니다.

상한에 도달하면 선택을 줄이거나 명시적 배치를 설계하고 조용히 자르지 마십시오. 차단된 계획은 없는 기능을 보완해야 합니다. 보고에는 최소 합성 재현, 버전, 프로필, 상태와 해시만 공유하고 보고서가 의도적으로 제외하는 개인 내용을 첨부하지 마십시오.

## 20 라이선스와 유지관리

자체 코드와 스키마는 Apache-2.0, 자체 문서는 CC-BY-4.0, 자체 합성 예제는 CC0-1.0입니다. 제삼자는 원래 라이선스를 유지합니다. 파일별 목록이 범위를 정하며 상용 앱 전체를 재라이선스하지 않습니다. 형식 구현에 Schall 구매는 필요하지 않습니다.

제안은 호환성, 보안, 개인정보, 예제와 시험을 설명해야 합니다. 수락, 구현, 검증과 공개는 별도 상태입니다. 기여는 DCO를 따릅니다. 공개 버전을 보존하고 호환성 파괴에는 정오표나 새 프로필을 씁니다. 번역은 영어와 용어집에 연결되며 publication.json은 실제 공개를 기록합니다.


## 기술 부록

### CLI

```sh
./bin/smem-tools --help
./bin/smem-tools --version
./bin/smem-tools capabilities
./bin/smem-tools validate json examples/hello.bundle.json
./bin/smem-tools pack json examples/hello.bundle.json sample.smemp --new
./bin/smem-tools check sample.smemp
./bin/smem-tools unpack sample.smemp json restored.json --new
python3 -I smem-validate.pyz portable-file/1 sample.smemp
```

```text
smem-tools pack json|markdown|jsonl INPUT NEW_OUTPUT --new
smem-tools check INPUT.smemp
smem-tools unpack INPUT.smemp json|markdown|jsonl NEW_OUTPUT --new
smem-tools validate json|markdown|jsonl INPUT
smem-tools convert json|markdown|jsonl INPUT json|markdown|jsonl NEW_OUTPUT --new
```

### Rust

```rust
use schall_smem_portable as sdk;
let limits = sdk::Limits::default();
let bundle = sdk::io::read("json", input.as_slice(), &limits)?;
let bytes = sdk::io::write("jsonl", &bundle, &limits)?;
let restored = sdk::io::read("jsonl", bytes.as_slice(), &limits)?;
assert_eq!(bundle, restored);
```

### JSON — fragment

```json
{"type":"decimal","value":"1.2300e+4"}
```

### Limits / limites / حدود / 限制

| Contract | objects | relations | values/nodes | bytes | seconds |
| --- | --- | --- | --- | --- | --- |
| normal CLI | 1000 | 8000 | 200000 | 64 MiB | 30 cooperative |
| exchange SDK default | 100000 | 200000 | 1000000 | 64 MiB | 120 cooperative |
| portable frame | 4096 entries | — | 1 MiB index | 64 MiB total | 30 cooperative |
| independent validator | 100000 records | 200000 refs | 1000000 | 64 MiB | 30 cooperative |

### Exit status

| CLI | Meaning |
| --- | --- |
| 0 | success |
| 2 | rejected |
| 3 | PublicationUncertain |

| Validator | Status |
| --- | --- |
| 0 | valid |
| 1 | invalid |
| 2 | unsupported |
| 3 | limit |
| 4 | io_error |

## 용어집

| ID | 용어집 |
| --- | --- |
| bundle | 번들 |
| revision | 리비전 |
| provenance | 출처 |
| projection | 투영 |
| required capability | 필수 기능 |
| publication uncertain | 게시 불확실 |
