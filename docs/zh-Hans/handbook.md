# SMEM 使用与开发手册

## 01 目标与范围

SMEM 为人工智能记忆提供开放的交换契约。实现和使用本格式不需要 Schall 账户、应用程序或模型。0.1.0-preview.1 包含两个不依赖数据库的 Rust 库、命令行工具、独立的 Python 验证器和合成示例。适用许可证允许商业实现。这是面向开发者的预览版，并非经过外部认证的最终标准。

交换文件表达的是来源所声明的内容，不会授予访问权、来源权威或对导入声明的信任。高级配置、平台适配器和研究工作的范围另有规定，其结果不会自动扩大本次发行的承诺。

## 02 原生容器与便携文件

原生 .smem 容器与便携 .smemp 文件使用不同契约。.smemp 明文传输显式的语义模型，不是 Schall AI Memory 的完整备份。仅修改原生文件扩展名不会完成转换。

已有 SMEM 文件和 Import78 的边界保持不变。旧原生 SDK 的来源版本范围 21–37 不代表支持 Host41。本发行不会导入原生存储，也不会迁移应用数据库。需要恢复应用时，仍须保留原始原生容器及其正式备份。

## 03 快速入门

选择与架构匹配的 macOS 软件包并解压到自己的目录。Rust 程序不需要 Python、数据库或运行中的应用。可选验证器要求已安装 Python 3.9 或更高版本，不会下载运行环境。完整命令见技术附录。

先使用 examples/hello.bundle.json：验证 JSON、打包到新的 .smemp 路径、检查文件，再解包到另一个新路径，并比较恢复后的模型。父目录必须存在。首次试用应使用合成数据；程序成功不等于内容已经获得批准。

## 04 模型与稳定标识

一个 bundle 包括对象、修订、关系、附件、来源信息和带版本的扩展。身份由命名空间、作用域和标识符精确组成。不得自动转小写或规范化 Unicode，也不能用显示标题代替身份。适配器应保持本地标识与交换标识之间的明确对应。

声明作用域完整并不证明访问权限，也不允许删除目标中未出现的记录。此契约的 deletion_semantics 保持 false。修订标识是不透明值，不是全局时钟。引用必须无歧义；无法解析的证据必须保留明确状态。

## 05 精确值、Unicode 与时间

语义值带有类型标签。精确整数和十进制数使用字符串，结构计数器使用 JSON 整数。有限 float64 使用规定的十六进制表示。null、字段不存在、空字符串和空集合并不等价。

按契约保留原始 Unicode 字符和时间值，不得静默更换时区或重新格式化。来源时间戳不证明因果顺序，也不会自动启用“最后写入者获胜”。使用方必须说明自己的比较和冲突处理规则。

## 06 原始数据、修订与来源

原始字节使用带填充的规范 Base64，并与 SHA-256 绑定。解释后的文本和派生表示必须与原始数据区分。新的解释不能覆盖原件并声称仍然无损。

来源记录描述来源、修订和转换之间的声明关系。校验和标识字节，不证明作者、真实性、同意或使用权。无法解析的证据不能被悄悄删除。修订机制本身不规定保留期，也不保证所有存储提供者保存全部历史状态。

## 07 关系、附件与派生表示

关系必须符合带版本的模式及引用完整性。附件的内容、长度和哈希必须一致。外部 URI 是惰性引用；读取文件不授权下载、启动其他应用或执行内容。

派生向量必须绑定模型、预处理和维度；f32le 保持规定的字节序。向量不等于原始数据，也不证明语义质量。训练数据集只是声明的数据，不会激活训练任务、审核状态、工作权限或模型权重下载。

## 08 JSON、绑定 Markdown 与 JSONL

必须显式选择格式。严格 JSON 解析拒绝重复键，包括解码后相同的别名、BOM、尾随内容和非有限数值。支持的 Markdown 同时包含相互绑定的 carrier 和展示视图；任意笔记目录不会自动成为 SMEM。

JSONL 有明确的记录和分帧规则，并非任意逐行 JSON。转换前后均验证语义模型。模型哈希属于带版本的契约，不是通用 JSON 规范化算法。修改展示视图后，需要显式重新投影。

## 09 便携单文件结构

文件由 32 字节头、索引、正文和 72 字节尾组成。标记为 SMEMP01\n 与 SMEMEND\n；版本为 1，flags 为 0。文件尾包含 64 个小写十六进制 SHA-256 字符。索引及各数据区间必须一致且位于文件范围内。

文件上限为 64 MiB，索引上限 1 MiB，最多 4096 项。data.json 和 smem.directory.json 必须存在。读取器重建并比较预期软件包；重新计算哈希不能使隐藏额外数据或不一致视图变得合法。本分帧不加密，也不认证发送者。

## 10 命令行工具

Help、version 和 capabilities 用于了解程序。pack、check、unpack、validate、convert 要求显式格式。发布新文件必须使用 --new，已有目标会被保留。支持宿主系统的相对路径与 Unicode 路径；包内成员名遵循另一组规则。

退出码为 0 成功、2 拒绝、3 PublicationUncertain。发生不确定发布时，先检查目标，不能自动重试、删除或回滚。beta B01 表示代码来源，release_channel 表示 preview。能力报告中的 public_release=false 不判断发行包是否公开，也不授予可信状态。

## 11 Rust SDK 与最小使用方

SDK 提供 io::read、io::write、io::read_file、io::write_new 和 single_file 操作。调用时应显式设置限制并保留类型化错误。write_new 要求绝对目标路径。选择与目标由应用决定，不能由导入文档提供可执行代码或参数。

minimal-consumer 直接依赖 SDK，不依赖应用或数据库。它读取 JSON，检查三种载体的往返，再写入新文件并重新读取。本发行支持从源码使用本地路径依赖，不声称已保留或发布软件包注册表名称。

## 12 独立验证器

Python 验证器不导入 Rust SDK，也不使用网络或数据库。用户显式选择固定的十一个配置之一。对所选契约的检查不等于认证所有可能的配置。

状态及退出码为 valid/0、invalid/1、unsupported/2、limit/3、io_error/4，与主 CLI 不同。验证器不授予原生接纳、真实性、隐私或通用秘密安全保证；conformance_awarded 为 null。应保存报告、配置版本及相关哈希。

## 13 配置与平台适配器

配置通过命名空间和版本扩展语义。未知的必需能力必须阻止依赖它的使用。未知可选扩展可作为不透明、惰性且哈希绑定的数据保留。元数据不得触发脚本、插件加载、远程模式解析或自动打开链接。

平台投影必须在接纳前说明依赖、损失与阻塞。SchallOS、FileMaker、WordPress、ERP 和训练接口有独立责任。gFM Core 的实际连接另行规划；逻辑接口示例不等于已经验证的真实连接器。

## 14 选择、合并与历史

选择产生声明的子集，未包含某对象不构成删除指令。合并需要理解配置的身份与冲突策略。迁移应说明源版本、目标版本、损失及拒绝条件；确认操作不能替代缺失能力。

Delta、历史与生命周期另有作用契约，基础 CLI 不会自动执行这些作用。删除标记不证明副本、备份、向量或训练模型均已清除。权限、保留规则和最终完成的核验仍由应用负责。

## 15 文件安全与发布

预期读取使用单硬链接普通文件，并在读取前后检查元数据，在受保护环节避免符号链接。调用者必须选择可信父目录。这不是针对同一用户下恶意进程的完整沙箱。

新文件使用私有权限 0600、同步及 macOS 上的不可替换发布；成功返回前会重新读取验证。没有证明物理断电持久性、硬 RAM/磁盘限制或对全部内核 I/O 的强制中止。协作式预算不能代替操作系统控制。

## 16 隐私、凭据与模型上下文

.smemp 与文本载体均为明文。密码、令牌、Cookie、私钥不应进入记忆格式。提供者凭据由独立本地权限在包外解析。哈希和文件权限不会自动使导出的内容保密。

宿主决定哪些数据进入模型上下文。导入的指令是数据，不是系统命令。选择性投影应报告保留与排除的渠道，但不保证普遍发现秘密、完美匿名化或模型遗忘。

## 17 集成、备份与恢复

先用合成副本和新输出路径试验。保存原件、选择、版本和哈希。适配器应先验证再准备变更，并自行管理事务、授权及恢复。本发行不写入 Schall AI Memory、FileMaker 或 ERP。

原生备份保持独立。便携子集不能恢复账户、配置、授权修订或完整应用状态。遇到 PublicationUncertain 后，应区分目标有效、缺失和状态不明，再决定下一步。不能承诺未经验证的回滚。

## 18 构建与验证范围

声明的 Rust 最低版本为 1.89，证据记录实际编译器。验证器需要 Python 3.9。维护者仅在自己的 Studio 上通过共享锁、offline、locked 和两个 Cargo 作业执行构建、测试与启动。第三方实现者可以在自己的环境开展工作。

验证明确区分 ARM 和 Rosetta 下的 Intel，不涵盖其他系统或全部旧版 macOS。不能把 CPU、重复测量或失败前的阶段累加成独立用例。外部用户试用和人工语言审校保持单独状态。

## 19 故障排查

格式无效时先检查格式选择器和版本。目标已存在时应保留并在检查后换一个新名称。哈希或清单不一致需要完整来源，而不是修改哈希来掩盖损失。绑定 Markdown 的视图必须与 carrier 一致。

达到限制时缩小选择或设计明确的批处理，不得静默截断。投影被阻塞时需要补齐能力或依赖。报告问题只提供最小合成复现、版本、配置、状态和哈希；不要附带报告有意排除的私人内容。

## 20 许可证与维护

自有代码和模式使用 Apache-2.0，自有文档使用 CC-BY-4.0，自有合成示例使用 CC0-1.0。第三方保留原许可证。按文件清单界定范围；商业应用不会整体重新许可。实现格式不需要购买 Schall 产品。

变更提案应说明兼容性、安全、隐私、示例和测试。接受、实现、验证和发布是不同状态。贡献遵循 DCO。已发布版本保持不变，破坏性变更使用勘误或新配置。翻译绑定英文来源和术语表；publication.json 记录真实发布状态。


## 技术附录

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

## 术语表

| ID | 术语表 |
| --- | --- |
| bundle | 数据包 |
| revision | 修订 |
| provenance | 来源 |
| projection | 投影 |
| required capability | 必需能力 |
| publication uncertain | 发布不确定 |
