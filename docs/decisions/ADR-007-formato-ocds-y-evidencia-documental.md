# ADR-007: Formato OCDS v0.1 y evidencia documental separada

- **Estado:** Aceptada para prototipo
- **Fecha:** 2026-12-15
- **Ámbito:** contrato de datos, normalización SECOP II y documentos

## Contexto

VigIA necesita una representación común para alimentar los indicadores y conservar la trazabilidad de procesos SECOP II obtenidos desde Datos Abiertos, OCDS histórico o Croma. Las fuentes no entregan siempre los mismos campos ni la misma granularidad. Además, los documentos publicados tienen metadatos que pueden representarse en OCDS, pero el análisis interno necesita información adicional como hash, descarga, OCR, páginas, fragmentos y revisión humana.

El uso indiscriminado de extensiones o la inclusión de resultados de riesgo dentro de un release OCDS confundiría datos publicados por la entidad con datos derivados por VigIA.

## Decisión

VigIA adoptará un **release package OCDS 1.1 v0.1** como contrato canónico de entrada del motor.

El formato tendrá dos capas relacionadas:

1. **Paquete OCDS:** datos publicados o normalizados del proceso, sus partes, etapas, valores, ofertas cuando existan, contratos y documentos publicados.
2. **Sidecar de evidencia de VigIA:** recuperación, hash, extracción/OCR, fragmentos, citas, uso por indicador y metadatos del análisis de IA.

La relación entre ambas capas se hará mediante `ocid`, `releaseId` y `Document.id`.

Las extensiones OCDS se adoptarán de forma selectiva y oficial. Una extensión solo se incluirá en `package.extensions` cuando el paquete contenga campos de esa extensión y la fuente tenga cobertura suficiente. No se creará una extensión local en v0.1.

## Reglas derivadas

- El núcleo OCDS se debe mapear antes de considerar una extensión.
- Los identificadores SECOP originales deben conservarse en provenance o almacenamiento raw.
- Las ausencias no se rellenan mediante inferencias: pueden producir `not_evaluable` en el análisis.
- No se debe convertir `numberOfTenderers`, respuestas o proveedores con respuestas en ofertas individuales sin demostrar equivalencia.
- No se debe inferir `awards[].date` a partir de una fecha de publicación, ni `contracts[].dateSigned` a partir de la fecha de inicio de ejecución.
- Los documentos publicados se ubican en `planning.documents`, `tender.documents`, `awards[].documents`, `contracts[].documents` o `contracts[].implementation.documents`, según la etapa.
- La extensión oficial Document Details puede aportar páginas y detalles de acceso cuando esos datos existan.
- Hash, MIME detectado, copia local, resultado HTTP, estado OCR, modelo de IA, prompt, fragmento y revisión humana se guardan fuera del release OCDS, en el esquema `vigia-analysis-evidence-0.1`.
- Las banderas, umbrales, explicaciones y resultados de VigIA no se agregan al OCDS de entrada como si fueran datos publicados.

## Alternativas descartadas

### Usar el JSON normalizado de cada proveedor como contrato del motor

Se descarta porque acoplaría los indicadores a nombres y estructuras de Croma, Socrata o una fuente histórica concreta.

### Meter toda la información documental en una extensión propia

Se descarta para v0.1 porque mezclaría metadatos publicados con estados de recuperación, OCR y resultados internos del análisis. Además, aún no se ha demostrado que esos campos constituyan una extensión de publicación reutilizable.

### Agregar los resultados de riesgo al release OCDS

Se descarta porque una señal de VigIA no es un hecho publicado por la entidad y requiere fórmula, umbral, procedencia, limitaciones y revisión.

### Declarar todas las extensiones oficiales desde el inicio

Se descarta porque una extensión solo debe declararse cuando se usan sus campos y la fuente cumple su semántica. La ausencia de cobertura no debe maquillarse declarando una extensión vacía.

## Consecuencias

### Positivas

- El motor recibe una interfaz estable y compatible con herramientas OCDS.
- Las fuentes SECOP pueden cambiar detrás de adaptadores.
- Los documentos siguen siendo navegables desde el proceso OCDS.
- El análisis documental es reproducible mediante hash, páginas y citas.
- Los resultados de riesgo permanecen separados de los datos de contratación publicados.
- Cardinal puede recibir releases OCDS con extensiones oficiales cuando la cobertura lo permita.

### Costes y riesgos

- Se deben mantener un normalizador OCDS y un contrato sidecar.
- Las extensiones oficiales deben fijarse por versión o commit antes de producción.
- Se necesita validar el paquete con el esquema OCDS y cada extensión declarada.
- El mismo documento puede aparecer en distintas etapas y se debe conservar su relación sin duplicar innecesariamente el objeto.
- Los enlaces públicos pueden quedar fuera de servicio, por lo que la evidencia necesita un estado de recuperación explícito.

## Artefactos

- `docs/architecture/ocds-vigia-v0.1.md`
- `docs/examples/vigia-ocds-package-v0.1.json`
- `docs/schemas/vigia-analysis-evidence-v0.1.schema.json`
- `docs/schemas/ocds-vigia-extension-lock-v0.1.json`
- `docs/examples/vigia-analysis-evidence-v0.1.json`

## Relación con otras decisiones

- `ADR-001` establece OCDS como contrato de datos del motor.
- `ADR-002` separa señales explicables de conclusiones jurídicas.
- `ADR-003` define los documentos como evidencia auditable y el uso limitado de IA.
- `ADR-005` define Cardinal como motor especializado detrás de un adaptador.
- `ADR-006` define la adopción selectiva de extensiones OCDS.
