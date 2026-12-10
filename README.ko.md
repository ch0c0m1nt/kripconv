# kripconv

[English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md)

`kripconv`는 기본적으로 텍스트를 EUC-KR로 인코딩하고, 유니코드 모드에서는 UTF-16LE로 인코딩해 IPv4 또는 IPv6 주소에 담습니다. 주소 목록을 다시 텍스트로 디코딩할 수도 있습니다. 주소는 바이트 컨테이너로 사용되며, 이 도구는 네트워크 트래픽을 전송하지 않습니다.

웹 예제는 [여기](https://ch0c0m1nt.github.io/kripconv-web/)에서 확인할 수 있습니다.

## 요구 사항

- Rust (에디션 2024)

## 사용법

기본 주소 형식은 IPv6입니다.

```sh
cargo run -- "안녕하세요"
```

IPv4를 선택하려면 다음과 같이 실행합니다.

```sh
cargo run -- --ipv4 "테스트"
```

지원하는 주소 형식 옵션:

- `v4`, `-4`, `--ipv4`: IPv4 사용
- `v6`, `-6`, `--ipv6`: IPv6 사용(기본값)

인코딩한 주소는 기본적으로 한 줄에 하나씩 출력됩니다. `-s`, `--sp` 또는
`--space`를 사용하면 공백으로 구분해 한 줄로 출력합니다.

```sh
cargo run -- --ipv4 --space "테스트"
```

`-d` 또는 `--decode`로 공백으로 구분된 주소 목록을 디코딩할 수 있습니다.

```sh
cargo run -- --decode --ipv4 "190.200.179.231 199.207.188.188 191.228.0.0"
```

위 주소는 `안녕하세요`로 디코딩됩니다.

주소를 파일에서 읽을 수도 있습니다. 파일에는 한 줄 또는 여러 줄로 주소를
넣을 수 있습니다.

```sh
cargo run -- --decode --ipv6 --file addresses.txt
```

`-f`는 `--file`의 별칭입니다. 인코딩할 텍스트는 명령줄 인수로 전달하거나
파일에서 읽을 수 있습니다.

```sh
cargo run -- --file message.txt
```

### 셀프 체크 퀴즈와 스포일러 방지

- 셀프 체크 퀴즈의 정답과 해설을 IP 주소로 인코딩해 함께 공개하면,
  독자는 답을 확인할 준비가 됐을 때 디코딩할 수 있습니다.
- 스포일러가 될 내용을 평문으로 게시하는 대신 인코딩해 공개할 수 있습니다.
  같은 내용을 여러 언어로 표현할 수 있습니다.

#### 영어 (UTF-16LE)

```sh
cargo run -- --unicode --space "The person with a limp is the culprit."
```

```text
5400:6800:6500:2000:7000:6500:7200:7300 6f00:6e00:2000:7700:6900:7400:6800:2000 6100:2000:6c00:6900:6d00:7000:2000:6900 7300:2000:7400:6800:6500:2000:6300:7500 6c00:7000:7200:6900:7400:2e00::
```

#### 한국어 (EUC-KR)

한국어 텍스트는 기본 EUC-KR 인코딩을 사용할 수 있으므로 유니코드 옵션이
필요하지 않습니다.

```sh
cargo run -- --space "걸음이 불편한 사람이 범인이다."
```

```text
b0c9:c0bd:c0cc:20ba:d2c6:edc7:d120:bbe7 b6f7:c0cc:20b9:fcc0:cec0:ccb4:d92e:0
```

#### 일본어 (UTF-16LE)

```sh
cargo run -- --unicode --space "足を引きずる人物が犯人だ。"
```

```text
b38d:9230:155f:4d30:5a30:8b30:ba4e:6972 4c30:af72:ba4e:6030:230::
```

## 인코딩 세부 사항 및 제한

- 기본적으로 텍스트는 `encoding_rs`의 EUC-KR 인코딩으로 변환됩니다.
  EUC-KR로 표현할 수 없는 문자는 인코딩 구현에서 대체 문자로 바뀝니다.
- `-u`, `--global` 또는 `--unicode`를 사용하면 UTF-16LE로 인코딩하고
  디코딩합니다. UTF-16LE는 EUC-KR의 문자 제한 없이 영어, 한국어, 일본어 등
  다양한 언어를 지원합니다. UTF-16LE 데이터에는 바이트 순서 표시(BOM)가
  포함되지 않습니다.
- 인코딩된 바이트는 순서대로 주소 옥텟에 저장됩니다. EUC-KR의 2바이트
  시퀀스와 UTF-16 코드 단위는 주소 경계에서 나뉘지 않습니다. UTF-16의
  서로게이트 쌍은 인접한 두 주소에 걸쳐 저장될 수 있습니다.
- 주소에는 순서 메타데이터가 없습니다. 인코딩한 순서대로 주소를 제공해야
  하며, 디코더는 입력 순서에 따라 각 주소의 옥텟을 연결합니다.
- 주소의 길이는 고정되어 있습니다. 사용하지 않는 옥텟은 0으로 채우며,
  디코더는 끝에 있는 0 패딩을 제거합니다.

이 도구는 간단한 텍스트-바이트 변환 예제이며, IP 네트워킹 프로토콜이
아닙니다.

## JavaScript 셀프 체크

`misc/decode.ts`는 React와 Angular 같은 TypeScript 프로젝트에서 사용할 수
있도록 `decodeAddresses(input, encoding)`을 내보냅니다. 공백으로 구분된
문자열이나 주소 배열을 받고, IPv4/IPv6를 자동으로 판별합니다. 기본 인코딩은
EUC-KR입니다. 유니코드 옵션으로 생성한 주소는 두 번째 인수로 `"utf-16le"`을
전달하세요. 브라우저 또는 Node.js 런타임에서 지정한 인코딩을 지원하는
`TextDecoder`를 제공해야 합니다.

```ts
import { decodeAddresses } from "./misc/decode";

const answer = decodeAddresses(addressInput);
const unicodeAnswer = decodeAddresses(addressInput, "utf-16le");
```

일반 JavaScript에서는 Node.js와 브라우저의 클래식 스크립트에서
`misc/decode.js`를 사용할 수 있습니다.

Node.js:

```js
const { decodeAddresses } = require("./misc/decode.js");
console.log(decodeAddresses("197.215.189.186 198.174.0.0"));
console.log(
  decodeAddresses("65.0.60.216 13.223.66.0 33.0.0.0", "utf-16le"),
);
```

브라우저:

```html
<script src="./misc/decode.js"></script>
<script>
  console.log(kripconv.decodeAddresses("197.215.189.186 198.174.0.0"));
  console.log(
    kripconv.decodeAddresses(
      "65.0.60.216 13.223.66.0 33.0.0.0",
      "utf-16le",
    ),
  );
</script>
```
