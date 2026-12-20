# Manual de SMEM

## 01 Finalidad y alcance

SMEM ofrece contratos abiertos para intercambiar memoria de sistemas de IA sin exigir una cuenta, aplicación o modelo de Schall. Esta edición 0.1.0-preview.1 incluye dos bibliotecas Rust sin base de datos, herramientas de línea de comandos, un validador Python independiente y ejemplos sintéticos. Puede implementarse comercialmente bajo las licencias indicadas. Es una versión preliminar para desarrolladores, no una certificación externa de un estándar definitivo.

El intercambio describe contenido declarado. No concede derechos de acceso, autoridad sobre la fuente ni confianza en afirmaciones importadas. Los adaptadores avanzados y la investigación tienen alcances propios; sus resultados no amplían automáticamente esta distribución.

## 02 Archivo nativo y archivo portátil

El contenedor nativo .smem y el archivo portátil .smemp son contratos diferentes. .smemp transporta un modelo explícito en texto sin cifrar; no es una copia de seguridad completa de Schall AI Memory. No debe renombrarse un contenedor nativo para abrirlo con estas herramientas.

Los archivos nativos existentes y el flujo Import78 conservan sus límites. El intervalo de fuentes 21–37 del SDK nativo no significa que se admita Host41. Esta edición no realiza una importación nativa ni migra el esquema de una aplicación. Conservar el original nativo sigue siendo obligatorio cuando se necesite restaurar la aplicación.

## 03 Primeros pasos

Elegir el paquete macOS correspondiente a la arquitectura y extraerlo en un directorio propio. Las herramientas Rust no requieren Python, una base de datos ni una aplicación abierta. El validador opcional requiere Python 3.9 o posterior ya instalado; no descarga componentes. Las instrucciones y los comandos compartidos aparecen en el apéndice técnico.

Empezar con examples/hello.bundle.json: validarlo, empaquetarlo en un destino nuevo, comprobar el archivo y desempaquetarlo en otro destino nuevo. Comparar el modelo restaurado. Los directorios padre deben existir. No usar datos de producción para la primera prueba y no interpretar la finalización correcta como aprobación del contenido.

## 04 Modelo e identidad

Un paquete agrupa objetos, revisiones, relaciones, adjuntos, procedencia y extensiones versionadas. La identidad combina exactamente espacio de nombres, ámbito e identificador. No se convierte a minúsculas, no se normaliza Unicode y no se sustituye por un título visible. Un adaptador debe conservar la relación entre identidad local e identidad intercambiada.

Un ámbito declarado completo no demuestra permisos ni permite borrar registros ausentes. deletion_semantics permanece false en este contrato. Los identificadores de revisión son opacos; no son relojes globales. La integridad exige referencias inequívocas y estados explícitos para evidencias que no puedan resolverse.

## 05 Valores, Unicode y tiempo

Los valores semánticos usan etiquetas de tipo. Enteros y decimales exactos se transportan mediante cadenas; los contadores estructurales siguen usando enteros JSON. Un float64 finito conserva su representación hexadecimal definida. null, campo ausente, cadena vacía y colección vacía tienen significados distintos.

Conservar los caracteres Unicode y los valores temporales originales según el contrato. No reformatear una fecha ni convertirla silenciosamente a otra zona. Una marca temporal de origen no garantiza orden causal ni justifica una política automática de «última escritura gana». El consumidor debe declarar la comparación que aplica.

## 06 Originales, revisiones y procedencia

Los bytes originales se conservan mediante Base64 canónico con relleno y una huella SHA-256 vinculada. El texto interpretado y las representaciones derivadas permanecen separados. Una nueva interpretación no debe sobrescribir el original para aparentar fidelidad.

La procedencia registra relaciones declaradas entre fuente, revisión y transformación. Una huella identifica bytes, no demuestra autoría, veracidad, autorización o consentimiento. Las evidencias no resueltas deben seguir visibles como tales. Las revisiones no introducen por sí mismas una política de retención ni garantizan que un proveedor conserve todos los estados históricos.

## 07 Relaciones, adjuntos y representaciones derivadas

Las relaciones deben respetar las referencias y la versión de su esquema. Un adjunto exige coherencia entre contenido, longitud y huella. Una URI externa es una referencia inerte: leer un paquete no autoriza descargarla, abrir una aplicación ni ejecutar contenido.

Los vectores derivados deben vincular modelo, preprocesamiento y dimensión; f32le conserva el orden de bytes definido. Un vector no equivale al original ni acredita calidad semántica. Los conjuntos de entrenamiento son datos declarados; no activan entrenamiento, revisión, derechos de trabajo o descargas de pesos.

## 08 JSON, Markdown vinculado y JSONL

Seleccionar siempre el formato explícitamente. JSON se analiza de forma estricta: se rechazan claves duplicadas, incluso alias tras decodificación, BOM, datos adicionales y números no finitos. El Markdown admitido contiene un carrier y una vista vinculados; no convierte automáticamente cualquier carpeta de notas en SMEM.

JSONL utiliza registros y encuadre definidos; cada línea no es un objeto arbitrario intercambiable. El SDK comprueba el modelo antes y después de convertir. La huella del modelo tiene un contrato versionado; no debe sustituirse por una supuesta canonicalización JSON universal. Una vista editada exige una nueva proyección explícita.

## 09 Encuadre del archivo portátil

El archivo contiene cabecera de 32 bytes, índice, cuerpo y pie de 72 bytes. Las marcas son SMEMP01\n y SMEMEND\n; versión 1 y flags 0. El pie contiene 64 caracteres hexadecimales minúsculos de SHA-256. El índice y los rangos deben ser coherentes y estar íntegramente dentro del archivo.

Los límites del encuadre son 64 MiB por archivo, 1 MiB de índice y 4096 entradas. data.json y smem.directory.json son obligatorios. El lector reconstruye y compara el paquete esperado: recalcular una huella no permite ocultar entradas adicionales ni una vista incoherente. El encuadre no cifra ni autentica a un emisor.

## 10 Herramientas de línea de comandos

Help, version y capabilities describen el programa. pack, check, unpack, validate y convert requieren selectores explícitos. Las operaciones que publican archivos requieren --new y nunca sustituyen deliberadamente un destino existente. Se admiten rutas relativas y Unicode del sistema anfitrión; los nombres internos del paquete tienen reglas distintas.

Los códigos de salida son 0 para éxito, 2 para rechazo y 3 para PublicationUncertain. Ante incertidumbre, inspeccionar el destino antes de reintentar; no borrarlo ni ejecutar una reversión automática. La referencia beta B01 indica ascendencia; release_channel indica preview. public_release=false en una capacidad no evalúa el estado de publicación de una distribución ni concede confianza.

## 11 SDK Rust y consumidor mínimo

El SDK ofrece io::read, io::write, io::read_file e io::write_new, además de las operaciones single_file. Deben pasarse límites explícitos y conservarse errores tipados. write_new requiere una ruta absoluta. Una aplicación debe decidir selección y ubicación; un documento importado no debe suministrar código ni opciones ejecutables.

El ejemplo minimal-consumer usa una dependencia directa del SDK, sin aplicación ni base de datos. Lee JSON, comprueba los tres formatos, escribe un archivo nuevo y vuelve a leerlo. Esta edición admite dependencias locales desde el código fuente. No afirma que los nombres de paquetes estén reservados o publicados en un registro.

## 12 Validador independiente

El validador Python no importa el SDK Rust ni necesita base de datos o red. Seleccionar uno de los once perfiles fijados y entregar el archivo explícitamente. Una comprobación estructural y semántica limitada no constituye una certificación completa de todos los perfiles posibles.

Sus estados y salidas son valid/0, invalid/1, unsupported/2, limit/3 e io_error/4. No confundirlos con las salidas del CLI. Las banderas de adopción nativa, autenticidad, privacidad y seguridad de secretos no se conceden; conformance_awarded es null. Conservar el informe junto con la versión del perfil y las huellas pertinentes.

## 13 Perfiles y adaptadores

Los perfiles añaden semántica mediante contratos versionados y espacios de nombres. Una capacidad requerida desconocida debe bloquear el uso que la necesita. Una extensión opcional desconocida puede conservarse opaca, inerte y vinculada por huella. Ninguna extensión permite ejecutar scripts, cargar plugins, resolver esquemas remotos o seguir enlaces automáticamente.

Las proyecciones de plataforma deben informar dependencias, pérdidas y bloqueos antes de cualquier adopción. Los puertos SchallOS, FileMaker, ERP, WordPress y entrenamiento tienen responsabilidades propias. La futura conexión gFM Core se planifica por separado; un ejemplo lógico no equivale a un conector probado con datos reales.

## 14 Selección, combinación e historial

Una selección produce un subconjunto declarado. Omitir un objeto no ordena borrarlo del destino. Los merges requieren política de identidad y conflicto consciente del perfil. Las migraciones deben expresar versión de origen y destino, pérdidas y condiciones de rechazo; no se fuerza una migración bloqueada con una simple confirmación.

Delta, historial y ciclo de vida necesitan un contrato de efectos propio. Las herramientas básicas no ejecutan automáticamente estos efectos. Un registro de borrado no demuestra eliminación de todas las réplicas, copias, vectores o modelos entrenados. La aplicación debe mantener sus propios permisos, políticas de retención y comprobaciones de finalización.

## 15 Seguridad de archivos y publicación

Las lecturas previstas utilizan archivos regulares de un solo enlace y comprobaciones de metadatos alrededor de la lectura; se evitan enlaces simbólicos en los puntos protegidos. El llamante debe elegir un directorio padre de confianza. Esto no es una sandbox contra otro proceso hostil del mismo usuario.

Los archivos nuevos usan permisos privados 0600, sincronización y publicación sin reemplazo en macOS. El readback precede al éxito informado. No se acredita resistencia física a cortes de alimentación, límites duros de RAM o disco ni interrupción garantizada de toda operación del kernel. Los presupuestos cooperativos no sustituyen controles del sistema operativo.

## 16 Privacidad, credenciales y contexto del modelo

.smemp y los carriers de texto son claros. Contraseñas, tokens, cookies y claves privadas no pertenecen al formato de memoria. Las credenciales de un proveedor permanecen fuera del paquete y se resuelven por una autoridad local separada. No asumir que una huella o un permiso de archivo hace privado el contenido exportado.

El anfitrión decide qué datos entran en el contexto de un modelo. Instrucciones importadas se tratan como datos, no como órdenes de sistema. Una proyección selectiva debe informar los canales conservados y excluidos; no garantiza detección universal de secretos, anonimización perfecta ni desaprendizaje de modelos.

## 17 Integración, respaldo y recuperación

Integrar primero mediante una copia sintética y un directorio de salida nuevo. Conservar originales y registrar selección, versiones y huellas. Un adaptador debe validar antes de preparar cambios y aplicar su propia transacción, permisos y recuperación. Esta edición no incluye escritura en Schall AI Memory, FileMaker o un ERP.

El respaldo nativo se mantiene separado. Un paquete portátil incompleto no restaura cuentas, configuración, revisiones de autorización ni estado completo de la aplicación. Tras una publicación incierta, distinguir archivo válido, ausente e indeterminado antes de decidir una nueva operación. Nunca prometer una reversión que no se haya verificado.

## 18 Compilación y cualificación

El mínimo declarado del código Rust es 1.89; la evidencia registra el compilador realmente usado. El validador requiere Python 3.9. El mantenedor ejecuta builds, pruebas y arranques únicamente en su Studio bajo bloqueo compartido, offline, locked y dos trabajos Cargo. Esa norma operativa no restringe a implementadores externos en sus propios equipos.

La cualificación publicada distingue ARM de Intel ejecutado mediante Rosetta. No demuestra otros sistemas operativos ni todas las versiones antiguas de macOS. No sumar repeticiones, CPUs o fases fallidas como casos independientes. La prueba externa con usuarios y la revisión lingüística humana se declaran por separado.

## 19 Diagnóstico

Ante formato inválido, verificar primero selector y versión. Si el destino existe, conservarlo y elegir otro nombre tras inspección. Una discrepancia de huella o inventario exige recuperar una fuente completa; no reparar las huellas para ocultar pérdidas. El Markdown vinculado debe corresponder al carrier.

Ante límites, reducir la selección o diseñar lotes explícitos; nunca truncar silenciosamente. Un plan bloqueado requiere la capacidad o dependencia ausente. Compartir solo un ejemplo sintético mínimo, versión, perfil, estado y huellas. Los informes evitan volcar contenido privado y no reemplazan una investigación sobre la fuente original.

## 20 Licencias y mantenimiento

El código y los esquemas propios usan Apache-2.0; la prosa propia, CC-BY-4.0; los ejemplos sintéticos propios, CC0-1.0. Las dependencias conservan sus licencias originales. El inventario por archivo determina el alcance; no se relicencia globalmente el producto comercial. No se requiere comprar Schall para implementar el formato.

Las propuestas deben explicar compatibilidad, seguridad, privacidad, ejemplos y pruebas. Aceptado, implementado, cualificado y publicado son estados distintos. Las contribuciones siguen el DCO. Preservar versiones publicadas, usar erratas y nuevos perfiles para rupturas. Las traducciones se vinculan al texto inglés y al glosario; publication.json registra el estado real de publicación.


## Apéndice técnico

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

## Glosario

| ID | Glosario |
| --- | --- |
| bundle | paquete |
| revision | revisión |
| provenance | procedencia |
| projection | proyección |
| required capability | capacidad requerida |
| publication uncertain | publicación incierta |
