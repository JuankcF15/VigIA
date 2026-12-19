# Formato OCDS de VigIA v0.1

- **Estado:** Borrador implementable
- **Fecha:** 2026-12-15
- **Contrato de entrada:** OCDS 1.1
- **Ámbito:** normalización de SECOP II, releases OCDS y evidencia documental
- **No es:** una nueva extensión OCDS ni un esquema de publicación oficial de Colombia Compra Eficiente

## 1. Decisión de diseño

VigIA utilizará un **paquete de releases OCDS 1.1** como representación canónica de los datos publicados o recuperados de SECOP II. El paquete será consumido por el adaptador del motor de indicadores.

La primera versión aplica estas reglas:

1. El núcleo OCDS se usa antes que cualquier extensión.
2. Solo se declaran extensiones oficiales cuando el paquete contiene campos de esa extensión y la fuente tiene cobertura suficiente.
3. Los campos originales de SECOP se conservan en el registro de procedencia o en almacenamiento raw; no se inventan campos OCDS para acomodar reglas analíticas.
4. Los resultados de VigIA —banderas, umbrales, puntuaciones, estados, explicaciones y citas— no se agregan al release OCDS de entrada.
5. La evidencia documental publicada se referencia con objetos OCDS `Document`; la extracción, OCR, hash y análisis se almacenan en un contrato sidecar de VigIA.
6. La ausencia de un campo se conserva como ausencia y se transforma en `not_evaluable` cuando impida evaluar un indicador.

## 2. Estructura de paquetes

El formato canónico es un **release package**:

```text
OCDS release package
├── uri
├── version
├── publishedDate
├── publisher
├── license
├── extensions
└── releases[]
    └── release
        ├── ocid
        ├── id
        ├── date
        ├── tag
        ├── initiationType
        ├── parties[]
        ├── buyer
        ├── planning
        ├── tender
        ├── awards[]
        ├── contracts[]
        └── relatedProcesses[]
```

El ejemplo completo está en [`docs/examples/vigia-ocds-package-v0.1.json`](../examples/vigia-ocds-package-v0.1.json).

En los snapshots enriquecidos, `release.tag` es acumulativo: siempre contiene `tender` y agrega `award`, `contract` e `implementation` cuando esas secciones tienen datos. La presencia de `bids` no crea un tag `bid`, porque esa no es una etiqueta OCDS válida; las ofertas permanecen bajo la extensión de ofertas.

## 3. Identificadores

| Concepto | Regla v0.1 | Ejemplo |
|---|---|---|
| `ocid` | Usar el identificador estable que conecta las etapas y datasets del mismo proceso; en SECOP II actual, `id_del_portafolio`/`CO1.BDOS` es la llave observada para contratos y documentos | `ocds-k50g02-CO1.BDOS.530647` |
| `release.id` | Identificador de la publicación o snapshot; debe distinguir procesos aunque compartan portafolio | `secop-CO1.REQ.530647-snapshot` |
| `tender.id` | Referencia del procedimiento publicada por SECOP; conservar `id_del_proceso`/`CO1.REQ` cuando no exista una referencia de entidad | `CO1.REQ.530647` |
| `award.id` | Identificador de adjudicación publicado por SECOP | `CO1.PCCNTR.646415` |
| `contract.id` | Identificador de contrato publicado por SECOP | `CO1.PCCNTR.646415` |
| `Document.id` | Identificador estable del documento dentro del proceso; preferir `id_documento` de SECOP | `secop-document-123456` |
| Parte/organización | Identificador estable y normalizado; conservar NIT y código SECOP en `identifier` o `additionalIdentifiers` cuando corresponda | `CO-NIT-800215807` |

No se debe confundir `id_del_portafolio`, `id_del_proceso`, `notice_uid`, OCID y número de contrato. En la fuente actual, `CO1.REQ` (`id_del_proceso`) identifica el proceso publicado, mientras que `CO1.BDOS` (`id_del_portafolio`) permite enlazar contratos y documentos relacionados; por eso no son intercambiables. El adaptador debe conservar todos los identificadores originales en provenance aunque solo uno sea usado como llave OCDS.

## 4. Mapeo SECOP II → OCDS

### 4.1 Procesos

| SECOP II | OCDS v0.1 | Observación |
|---|---|---|
| `id_del_proceso` / `notice_uid` | `tender.id`, `release.id` de snapshot y provenance | `CO1.REQ` identifica el proceso de la fuente; no sustituirlo por el portafolio |
| `fecha_de_publicacion_del` | `release.date` cuando represente la fecha de publicación del evento | Si solo hay fecha sin hora, usar una hora convencional y documentar la transformación |
| `entidad`, `nit_entidad` | `parties[]`, `buyer`, `tender.procuringEntity` | La entidad completa se declara una vez en `parties[]` |
| `nombre_del_procedimiento` | `tender.title` | Mantener español con `language: "es"` |
| `descripci_n_del_procedimiento` | `tender.description` | No limpiar el texto de modo que se pierda el original |
| `precio_base` | `tender.value.amount` con `currency: "COP"` | Validar que sea el valor estimado del proceso |
| `modalidad_de_contratacion` | `tender.procurementMethod` + `procurementMethodDetails` | Usar código OCDS para el método y conservar nombre local en details |
| `justificaci_n_modalidad_de` | `tender.procurementMethodRationale` | La causal jurídica detallada puede requerir la extensión oficial Legal basis |
| `codigo_principal_de_categoria` | `tender.items[].classification` | `scheme: "UNSPSC"`; conservar código observado |
| `fecha_de_recepcion_de` | `tender.tenderPeriod.endDate` | No usarlo como fecha de adjudicación |
| `proveedores_unicos_con` y respuestas | `tender.numberOfTenderers` solo si se demuestra equivalencia | En caso contrario, conservar como métrica/provenance y no convertirlo automáticamente |
| `urlproceso` | `tender.documents[].url` | El enlace es la página del proceso, no necesariamente un archivo |
| `id_adjudicacion`, `fecha_adjudicacion`, `valor_total_adjudicacion` | `awards[]` | No completar `awards[].date` si solo existe una fecha de publicación o apertura |

### 4.2 Contratos

| SECOP II | OCDS v0.1 | Observación |
|---|---|---|
| `id_contrato` | `contracts[].id` | Obligatorio cuando exista contrato |
| `id_adjudicacion` | `contracts[].awardID` | Debe apuntar a un `awards[].id` del mismo `ocid` |
| `fecha_de_firma` | `contracts[].dateSigned` | No sustituir por fecha de inicio de ejecución |
| `fecha_de_inicio_del_contrato`, `fecha_de_fin_del_contrato` | `contracts[].period.startDate`, `contracts[].period.endDate` | Conservar zona horaria o transformación aplicada |
| `valor_del_contrato` | `contracts[].value` | `currency: "COP"` cuando la fuente lo indique |
| `proveedor_adjudicado`, `documento_proveedor` | `parties[]` + `awards[].suppliers` | El proveedor debe ser referenciado, no duplicado en cada bloque |
| `dias_adicionados` y modificaciones | `contracts[].amendments[]` o extensión oficial de cambios cuando exista evidencia suficiente | Días adicionados no equivalen a valor de adición |
| `valor_facturado`, `valor_pagado`, transacciones | `contracts[].implementation` cuando la fuente tenga detalle compatible | No convertir acumulados en transacciones individuales inventadas |
| PAA `procesos_relacionados`, `valor_total_esperado`, `descripcion` | `planning.budget` + `planning.rationale` | Se selecciona la versión más reciente vinculable; el historial completo queda pendiente de preservación fuera del release |
| Ejecución `identificadorcontrato`, fechas de entrega y plan | `contracts[].implementation.milestones[]` | Se conservan hitos vinculados al contrato; porcentajes y cantidades quedan raw hasta pasar por calidad |

## 5. Política de extensiones oficiales

Las extensiones se declaran en `package.extensions` mediante la URL de su `extension.json`. El paquete debe declarar únicamente las extensiones realmente utilizadas en sus releases.

### Extensiones oficiales candidatas para VigIA

| Extensión | Uso | Estado v0.1 |
|---|---|---|
| [Bid statistics and details](https://extensions.open-contracting.org/en/extensions/bids/) | Ofertas individuales, estado, valores y estadísticas de ofertas | **Activa P0** en el importador cuando el release contiene `bids.details` o `bids.statistics` |
| [Lots](https://extensions.open-contracting.org/en/extensions/lots/) | Lotes y relación entre lotes, ítems, ofertas, adjudicaciones o contratos | Candidata P0/P1; **pendiente** hasta demostrar relaciones por lote |
| [Enquiries](https://extensions.open-contracting.org/en/extensions/enquiries/master/) | Preguntas y respuestas | Candidata P1; activar con registros vinculables |
| [Document Details](https://extensions.open-contracting.org/en/extensions/documentation_details/master/) | `pageStart`, `pageEnd`, acceso y autor del documento | Activar cuando se publiquen referencias de página o acceso |
| [Legal basis](https://extensions.open-contracting.org/en/extensions/legalBasis/) | Base legal del procedimiento | Candidata P1; requiere mapeo jurídico real |
| [Procurement method rationale classifications](https://extensions.open-contracting.org/en/extensions/procurement_method_rationale/) | Clasificación de la justificación del método | Candidata P1; requiere catálogo local/normativo |
| [Selection Criteria](https://extensions.open-contracting.org/en/extensions/selectionCriteria/) | Condiciones y criterios de participación | Candidata P1; normalmente requiere documentos |
| [Unstructured changes](https://extensions.open-contracting.org/en/extensions/unstructured_changes/) | Descripción de cambios no estructurados | Candidata P1; **pendiente** hasta conservar old/new value y `where` sin inferencias |
| Amendment rationale classifications | Clasificación controlada del motivo de una modificación | Candidata P1; **pendiente** de catálogo jurídico y mapeo estable. `amendmentRationale` textual ya usa el núcleo OCDS |
| [Contract Completion](https://extensions.open-contracting.org/en/extensions/contract_completion/) | Valor final y fecha de cierre de implementación | Futura; la ejecución actual solo incorpora hitos y no define todavía un valor final |
| [Statistics](https://github.com/open-contracting-extensions/ocds_statistics_extension) | Estadísticas publicadas del proceso | No activar aún: las métricas de SECOP observadas presentan duplicados/contradicciones |

Las URLs exactas fijadas para una ejecución están registradas en [`docs/schemas/ocds-vigia-extension-lock-v0.1.json`](../schemas/ocds-vigia-extension-lock-v0.1.json). En el código actual, `Bids` se declara solo si el contenido del paquete contiene ofertas; no se declaran por anticipación `Lots`, `Unstructured changes`, `Amendment rationale classifications` ni `Contract Completion`.

## 6. Tratamiento documental

### 6.1 Documentos publicados: dentro de OCDS

Los documentos que la entidad o la plataforma publican como parte del proceso se modelan con `Document` y se colocan según su etapa:

| Etapa | Ubicación OCDS |
|---|---|
| Planeación | `planning.documents[]` |
| Convocatoria, pliego, anexos, observaciones y respuestas | `tender.documents[]` |
| Informe o acto de adjudicación | `awards[].documents[]` |
| Contrato firmado y garantías | `contracts[].documents[]` |
| Informes de ejecución, actas y liquidación | `contracts[].implementation.documents[]` |

Cada documento publicado debe incluir, cuando exista:

```json
{
  "id": "secop-document-123456",
  "documentType": "evaluationReports",
  "title": "Informe de evaluación",
  "description": "Documento publicado por la entidad",
  "url": "https://community.secop.gov.co/...",
  "datePublished": "2024-06-20T15:00:00Z",
  "format": "application/pdf",
  "language": "es"
}
```

El `documentType` usa la codelist abierta de OCDS. Para categorías específicas de SECOP que no tengan una equivalencia oficial, v0.1 usa el tipo más cercano y conserva el nombre original en `title`, `description` y provenance. No se crea una codelist colombiana todavía.

### 6.2 Metadatos de acceso: extensión oficial Document Details

Cuando la fuente o el proceso de extracción tenga referencias publicadas de página o acceso, se puede agregar la extensión oficial:

```json
{
  "id": "secop-document-123456",
  "pageStart": "14",
  "pageEnd": "18",
  "accessDetails": "Disponible mediante el enlace público de SECOP II"
}
```

Los campos `pageStart` y `pageEnd` deben referirse a la paginación impresa del documento, no necesariamente al número mostrado por el lector PDF.

### 6.3 Evidencia de VigIA: fuera del release OCDS

La descarga y el análisis generan información que **no es parte del dato OCDS publicado**:

- URL de copia local;
- fecha y hora de descarga;
- HTTP status y resultado de recuperación;
- hash SHA-256;
- tamaño real y MIME detectado;
- estado de texto/OCR;
- motor y versión de OCR;
- páginas y fragmentos utilizados por un indicador;
- modelo de lenguaje, versión de prompt y resultado de extracción;
- estado del indicador y limitaciones.

Estos datos se almacenan en `vigia-analysis-evidence-v0.1.schema.json`, relacionados mediante:

```text
analysis.ocid = ocds.ocid
analysis.release_id = ocds.release.id
analysis.document_id = ocds.*.documents[].id
```

Así se evita afirmar que un hash, una cita de IA o una bandera de riesgo fueron publicados por SECOP.

## 7. Flujo documental completo

```text
Documento publicado en SECOP
          ↓
Documento OCDS: id, tipo, título, URL, etapa
          ↓
Inventario VigIA y descarga controlada
          ↓
Hash + MIME + tamaño + fecha + HTTP status
          ↓
Extracción de texto o OCR
          ↓
Fragmentos con página y coordenadas opcionales
          ↓
Indicador documental / explicación con citas
          ↓
Resultado separado de análisis VigIA
```

La IA no modifica la release OCDS ni decide por sí sola si un documento cumple una obligación. Puede extraer, clasificar y proponer evidencia; la regla determinista y la revisión humana conservan la decisión.

## 8. Estados documentales mínimos

| Estado | Significado |
|---|---|
| `listed` | El documento está listado en la fuente |
| `downloaded` | El archivo fue recuperado y su hash fue calculado |
| `scanned` | Se recuperó, pero requiere OCR |
| `extracted` | Se obtuvo texto utilizable |
| `unsupported` | Formato no soportado por el pipeline |
| `too_large` | Supera el límite configurado |
| `unavailable` | URL registrada, pero no se pudo recuperar |
| `not_listed` | No aparece en la fuente consultada; no significa que nunca haya existido |
| `quality_issue` | Metadatos contradictorios, corruptos o duplicados |

## 9. Qué queda fuera de v0.1

- Una extensión OCDS propia de VigIA.
- Insertar `riskScore`, `flagged`, `not_evaluable` o explicaciones dentro del release de entrada.
- Inferir ofertas individuales a partir de `numberOfTenderers` o respuestas.
- Inferir fechas jurídicas a partir de fechas de publicación o ejecución.
- Representar modificaciones contractuales sin valor, fecha o justificación verificables.
- Usar todas las extensiones oficiales sin medir cobertura.
- Crear una codelist colombiana para nombres documentales antes de completar el inventario.

## 10. Validación pendiente

Antes de llamar estable a v0.1 se debe:

1. validar el paquete de ejemplo con el esquema OCDS 1.1;
2. validar cada extensión declarada contra su `extension.json` fijado;
3. ejecutar el adaptador con al menos un proceso de Datos Abiertos y uno de Croma;
4. comprobar que `awardID`, partes, documentos y contratos se pueden seguir por identificador;
5. probar ausencias y contradicciones sin convertirlas en `not_flagged`;
6. comprobar que el sidecar documental conserva hash, páginas y referencias al documento OCDS;
7. mantener actualizado el lockfile de extensiones y revisar sus hashes o commits antes de cada cambio de versión.

## Referencias

- [OCDS Release Reference](https://standard.open-contracting.org/latest/en/schema/reference/)
- [OCDS Extensions Guidance](https://standard.open-contracting.org/latest/en/guidance/map/extensions/)
- [OCDS Extension Explorer](https://extensions.open-contracting.org/en/extensions/)
- `docs/decisions/ADR-001-contrato-de-datos-OCDS.md`
- `docs/decisions/ADR-002-indicadores-como-senales-con-evidencia.md`
- `docs/decisions/ADR-003-documentos-como-evidencia-y-componente-IA.md`
- `docs/decisions/ADR-005-cardinal-como-motor-especializado.md`
- `docs/decisions/ADR-006-adopcion-selectiva-de-extensiones-ocds.md`
