# Manual SMEM

## 01 Objetivo e âmbito

SMEM define contratos abertos para trocar memória de sistemas de IA sem exigir conta, aplicação ou modelo Schall. A edição 0.1.0-preview.1 inclui duas bibliotecas Rust sem base de dados, ferramentas de linha de comandos, validador Python independente e exemplos sintéticos. As licenças indicadas permitem implementações comerciais. Trata-se de uma versão preliminar para programadores, não de uma certificação externa de um padrão definitivo.

O intercâmbio descreve conteúdo declarado. Não concede acesso, autoridade sobre a fonte ou confiança nas afirmações importadas. Perfis avançados, adaptadores e investigação têm âmbitos separados; os seus resultados não ampliam automaticamente esta distribuição.

## 02 Formato nativo e ficheiro portátil

O contentor nativo .smem e o ficheiro portátil .smemp obedecem a contratos diferentes. .smemp transporta um modelo explícito em texto simples. Não é uma cópia de segurança completa de Schall AI Memory; mudar a extensão de um contentor nativo não o converte.

Os ficheiros existentes e Import78 mantêm os seus limites. O intervalo de fontes 21–37 do SDK nativo não implica suporte de Host41. Esta edição não importa para o armazenamento nativo nem migra esquemas de aplicações. Guardar o original continua a ser necessário para restaurar a aplicação.

## 03 Primeiros passos

Extrair o pacote macOS adequado à arquitetura para uma pasta própria. A ferramenta Rust não precisa de Python, base de dados ou aplicação aberta. O validador opcional exige Python 3.9 ou posterior já instalado; não descarrega componentes. O apêndice técnico reúne os comandos completos.

Começar com examples/hello.bundle.json: validar, criar um .smemp novo, verificar e extrair para outro destino novo. Comparar o modelo restaurado. As pastas superiores devem existir. Usar dados sintéticos e não confundir sucesso técnico com aprovação dos conteúdos.

## 04 Modelo e identidade

Um bundle contém objetos, revisões, relações, anexos, proveniência e extensões versionadas. A identidade combina exatamente namespace, âmbito e identificador. Não há conversão para minúsculas nem normalização Unicode; títulos legíveis não substituem identificadores. Os adaptadores mantêm a correspondência com as identidades locais.

Um âmbito declarado completo não demonstra permissões nem autoriza apagar elementos ausentes. deletion_semantics permanece false. Os identificadores de revisão são opacos, não relógios globais. As referências devem ser inequívocas; evidências não resolvidas mantêm um estado explícito.

## 05 Valores, Unicode e tempo

Os valores semânticos usam tipos explícitos. Inteiros e decimais exatos são cadeias; contadores estruturais são inteiros JSON. float64 finito usa a representação hexadecimal definida. null, propriedade ausente, cadeia vazia e coleção vazia têm significados distintos.

Preservar os caracteres e valores temporais originais segundo o contrato. Não converter fusos nem reformular datas silenciosamente. O tempo declarado pela fonte não estabelece causalidade nem autoriza uma política automática de «vence a última escrita». O consumidor declara a comparação que aplica.

## 06 Originais, revisões e proveniência

Os bytes originais usam Base64 canónico com preenchimento e ligação SHA-256. Texto interpretado e representações derivadas ficam separados. Uma nova interpretação não substitui o original para simular fidelidade.

A proveniência regista relações declaradas entre fonte, revisão e transformação. Uma soma de controlo identifica bytes, não prova autoria, verdade, consentimento ou direitos. Evidências não resolvidas não devem desaparecer. As revisões não impõem retenção histórica nem garantem que todos os fornecedores preservem todos os estados.

## 07 Relações, anexos e derivados

As relações obedecem ao esquema e à integridade das referências. Conteúdo, comprimento e hash dos anexos devem coincidir. Uma URI externa é inerte: ler o pacote não autoriza descarregar, abrir programas ou executar conteúdo.

Vetores derivados ligam modelo, pré-processamento e dimensão; f32le conserva a ordem de bytes prevista. Não equivalem ao original nem demonstram qualidade semântica. Conjuntos de treino são dados declarados; não ativam tarefas, permissões, revisões ou transferências de pesos.

## 08 JSON, Markdown vinculado e JSONL

Selecionar explicitamente o formato. O analisador JSON rejeita chaves duplicadas, incluindo aliases descodificados, BOM, dados adicionais e números não finitos. O Markdown suportado contém carrier e vista vinculados; não transforma automaticamente um arquivo de notas arbitrário em SMEM.

JSONL tem registos e enquadramento definidos, não uma sequência livre de objetos. A conversão valida o modelo antes e depois. O hash do modelo é versionado; não é uma canonicalização JSON universal. Editar uma vista exige nova projeção explícita.

## 09 Estrutura do ficheiro portátil

O ficheiro contém cabeçalho de 32 bytes, índice, corpo e rodapé de 72 bytes. As marcas são SMEMP01\n e SMEMEND\n; versão 1, flags 0. O rodapé contém 64 caracteres hexadecimais minúsculos SHA-256. Os intervalos devem ser coerentes com o índice e permanecer dentro do ficheiro.

Limites: 64 MiB por ficheiro, 1 MiB de índice e 4096 entradas. data.json e smem.directory.json são obrigatórios. O leitor reconstrói o pacote esperado: recalcular o hash não legitima dados extra ocultos nem uma vista incoerente. O enquadramento não cifra nem autentica o remetente.

## 10 Linha de comandos

Help, version e capabilities descrevem o programa. pack, check, unpack, validate e convert exigem seletores explícitos. Publicar um ficheiro exige --new e conserva destinos existentes. Caminhos relativos e Unicode do anfitrião são aceites; nomes internos obedecem a outras regras.

Saídas: 0 sucesso, 2 rejeição, 3 PublicationUncertain. Perante incerteza, inspecionar o destino antes de repetir, sem o apagar nem reverter automaticamente. beta B01 indica a origem; release_channel indica preview. public_release=false nas capacidades não certifica o estado da distribuição nem atribui confiança.

## 11 SDK Rust e consumidor mínimo

Usar io::read, io::write, io::read_file, io::write_new e single_file com limites explícitos. Preservar erros tipados. write_new requer caminho absoluto. A aplicação escolhe seleção e destino; documentos importados não fornecem código ou opções executáveis.

minimal-consumer tem uma dependência direta do SDK, sem aplicação ou base de dados. Lê JSON, testa os três carriers, escreve num destino novo e volta a ler. Esta edição suporta dependências locais do código-fonte. Não afirma reserva ou publicação dos nomes de pacotes num registry.

## 12 Validador independente

O validador Python não importa o SDK Rust e não precisa de rede ou base de dados. Selecionar um dos onze perfis fixados. A verificação do contrato escolhido não certifica todos os perfis possíveis.

Estados e saídas: valid/0, invalid/1, unsupported/2, limit/3, io_error/4. Diferem das saídas do CLI. Não atribui adoção nativa, autenticidade, privacidade ou segurança universal de segredos; conformance_awarded é null. Conservar relatório, versão do perfil e hashes relevantes.

## 13 Perfis e adaptadores

Os perfis acrescentam semântica através de namespaces e versões. Uma capacidade requerida desconhecida bloqueia a utilização dependente. Uma extensão opcional desconhecida pode conservar-se opaca, inerte e ligada por hash. Nenhum metadado autoriza scripts, plugins, esquemas remotos ou abertura automática de links.

Projeções de plataforma expõem dependências, perdas e bloqueios antes da adoção. SchallOS, FileMaker, WordPress, ERP e treino têm portas separadas. A ligação gFM Core será planeada à parte; uma porta lógica não equivale a um conector real já validado.

## 14 Seleção, merge e histórico

Uma seleção é um subconjunto declarado. Omissão não significa ordem de eliminação. Merge requer política explícita de identidade e conflitos consciente do perfil. Migrações declaram versões, perdas e condições de rejeição; uma confirmação não supera uma capacidade inexistente.

Delta, histórico e ciclo de vida têm contratos de efeitos próprios. O CLI básico não os executa automaticamente. Um tombstone não prova eliminação de réplicas, backups, vetores ou modelos. Permissões, retenção e comprovação de finalidade continuam a ser responsabilidade da aplicação.

## 15 Segurança de ficheiros

As leituras previstas usam ficheiros regulares com uma ligação e verificações de metadados antes e depois, evitando links simbólicos nos pontos protegidos. O chamador escolhe uma pasta superior fiável. Isto não é uma sandbox contra um processo hostil do mesmo utilizador.

Ficheiros novos usam 0600, sincronização e publicação sem substituição em macOS. O readback antecede o sucesso. Não se demonstram resistência física a falhas de energia, limites rígidos de RAM/disco ou interrupção de todo o I/O do kernel. Orçamentos cooperativos não substituem controlos do sistema.

## 16 Privacidade, credenciais e IA

.smemp e carriers textuais estão em claro. Palavras-passe, tokens, cookies e chaves privadas não pertencem ao formato de memória. Credenciais dos fornecedores são resolvidas externamente por autoridade local separada. Hashes e permissões não tornam privado o conteúdo exportado.

O anfitrião decide que dados entram no contexto do modelo. Instruções importadas são dados, não ordens de sistema. Uma projeção seletiva informa os canais mantidos e excluídos; não garante deteção universal de segredos, anonimização perfeita ou desaprendizagem de modelos.

## 17 Integração e recuperação

Testar primeiro com cópias sintéticas e destinos novos. Conservar originais, seleções, versões e hashes. Um adaptador valida antes de preparar alterações e gere a sua transação, permissões e recuperação. Esta distribuição não escreve em Schall AI Memory, FileMaker ou ERP.

O backup nativo permanece separado. Um subconjunto portátil não restaura contas, configuração, revisões de autorização ou todo o estado da aplicação. Após PublicationUncertain distinguir resultado válido, ausente e indeterminado antes de decidir. Não prometer rollback sem comprovação.

## 18 Build e qualificação

O mínimo Rust declarado é 1.89; os comprovativos identificam o compilador real. Python 3.9 é necessário para o validador. O mantenedor executa builds, testes e arranques apenas no seu Studio com bloqueio partilhado, offline, locked e dois jobs Cargo. Implementadores externos podem usar os seus próprios ambientes.

A qualificação distingue ARM de Intel sob Rosetta; não abrange outros sistemas nem todas as versões macOS antigas. CPUs, repetições e tentativas falhadas não somam casos independentes. Piloto externo e revisão linguística humana têm estados separados.

## 19 Diagnóstico

Para formato inválido, verificar seletor e versão. Se o destino existir, conservá-lo e escolher outro nome após inspeção. Divergência de hash ou inventário exige fonte completa, não reparar hashes para esconder perdas. A vista Markdown deve coincidir com o carrier.

Perante limites, reduzir seleção ou criar lotes explícitos, sem truncar silenciosamente. Um plano bloqueado precisa da capacidade ausente. Partilhar apenas reprodução sintética mínima, versão, perfil, estado e hashes. Não anexar conteúdo privado que os relatórios deliberadamente excluem.

## 20 Licenças e manutenção

Código e esquemas próprios usam Apache-2.0, prosa própria CC-BY-4.0 e exemplos sintéticos próprios CC0-1.0. Terceiros mantêm licenças originais. O inventário por ficheiro define o âmbito; o produto comercial não é globalmente relicenciado. Não é preciso comprar Schall para implementar o formato.

Propostas descrevem compatibilidade, segurança, privacidade, exemplos e testes. Aceite, implementado, qualificado e publicado são estados distintos. Aplica-se o DCO. Preservar versões publicadas; usar erratas e novos perfis para ruturas. Traduções ligam-se ao inglês e ao glossário; publication.json regista a publicação efetiva.


## Apêndice técnico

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

## Glossário

| ID | Glossário |
| --- | --- |
| bundle | pacote |
| revision | revisão |
| provenance | proveniência |
| projection | projeção |
| required capability | capacidade requerida |
| publication uncertain | publicação incerta |
