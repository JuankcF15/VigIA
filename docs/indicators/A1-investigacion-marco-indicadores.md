# Etapa A1 — Marco normativo, catálogo OCP y priorización

**Proyecto:** SECOP — sistema de apoyo al monitoreo de riesgos en contratación pública  
**Actividades:** A1.1, A1.2 y A1.3  
**Fecha de corte de la investigación:** 2026-12-09  
**Población de referencia del anteproyecto:** procesos de licitación pública publicados en SECOP II entre 2024-01-01 y 2025-12-31.

## 1. Alcance y advertencias

Este documento es un insumo de investigación aplicada, no un concepto jurídico. La herramienta propuesta identifica señales que justifican revisión; no determina por sí sola la existencia de corrupción, ilegalidad, responsabilidad disciplinaria o detrimento. La vigencia y aplicabilidad de una regla debe comprobarse para la entidad, modalidad, sector, fecha y régimen jurídico del proceso.

La guía OCP 2024 contiene 73 indicadores y los mapea a OCDS. Sin embargo, que un campo exista en OCDS no significa que SECOP II lo publique con cobertura, granularidad o calidad suficiente. La priorización de este documento cruza el catálogo con los datos observables en: (i) releases OCDS de Colombia, (ii) conjuntos de datos abiertos SECOP II, (iii) la API normalizada de Croma y (iv) documentos adjuntos de SECOP.

## 2. Resultado ejecutivo

### 2.1 A1.1 — Marco normativo

La matriz normativa identifica cuatro obligaciones transversales que deben convertirse en condiciones de evidencia:

1. **Planeación:** necesidad, estudios previos, análisis del sector, presupuesto, riesgos y PAA.
2. **Selección:** modalidad jurídicamente procedente, reglas claras, requisitos proporcionales, competencia y selección objetiva.
3. **Publicidad y trazabilidad:** publicación de actuaciones, documentos, modificaciones y contrato en SECOP.
4. **Ejecución y control:** garantías, supervisión, modificaciones, pagos, liquidación y responsabilidad.

### 2.2 A1.2 — Catálogo candidato

Se incorporan los 73 indicadores OCP 2024 en `A1.2-catalogo-candidato.csv`. Cada indicador conserva su identificador y nombre original, y se clasifica por señal OCP y etapa dominante.

### 2.3 A1.3 — Priorización

La priorización de este documento es el resultado de investigación inicial. La decisión de implementación vigente se mantiene en `A1.3-catalogo-priorizado.csv` y en `A1.3-revision-datos-y-dependencias.md`, donde el núcleo se limita a procesos de licitación pública y separa indicadores estructurados, documentales y extensiones futuras.

Los indicadores que dependen de contratación directa o de una población multimodal —por ejemplo R013, R049, R054 y R055— no deben mezclarse automáticamente con la población principal de licitación pública. R052 queda reservado para análisis longitudinal y multimodal. Las etiquetas `ocp_direct`, `ocp_derived`, `secop_vigia_extension` y `base_metric` distinguen lo que proviene directamente de OCP de lo que es una extensión metodológica de VigIA.

Los indicadores que exigen ofertas individuales, beneficiarios finales, pagos, subcontratación completa u OCR no se consideran resueltos solo porque el campo exista en OCDS. Requieren cobertura medida, reglas de calidad, evidencia reproducible y una política explícita de `not_evaluable`.

## 3. Fuentes y evidencia consultada

### Normativa y doctrina

- [Ley 80 de 1993 — Función Pública](https://www.funcionpublica.gov.co/eva/gestornormativo/norma.php?i=304): Estatuto General de Contratación; principios, fines, transparencia, economía, responsabilidad, pliegos, licitación y ejecución.
- [Ley 1150 de 2007 — ANCP-CCE](https://relatoria.colombiacompra.gov.co/normativa/ley-1150-de-2007/): modalidades de selección, contratación electrónica, selección objetiva, publicidad y adjudicación.
- [Ley 1474 de 2011 — Función Pública](https://www.funcionpublica.gov.co/eva/gestornormativo/norma.php?i=43292): prevención, inhabilidades, medidas anticorrupción, control y transparencia.
- [Ley 1712 de 2014 — marco de transparencia y acceso](https://www.funcionpublica.gov.co/eva/gestornormativo/norma.php?i=56882): máxima publicidad, excepciones y acceso a información pública.
- [Ley 1581 de 2012 — protección de datos personales](https://www.funcionpublica.gov.co/eva/gestornormativo/norma.php?i=49981): tratamiento, finalidad, circulación restringida y seguridad de datos personales.
- [Ley 2195 de 2022 — transparencia y lucha contra la corrupción](https://www.funcionpublica.gov.co/eva/gestornormativo/norma.php?i=175606): prevención, transparencia y responsabilidad de personas jurídicas.
- [Ley 1882 de 2018](https://www.funcionpublica.gov.co/eva/gestornormativo/norma_pdf.php?i=84899) y Ley 2022 de 2020: documentos tipo y reglas especiales para procesos a los que resulten aplicables.
- [Decreto 1082 de 2015 — Relatoría ANCP-CCE](https://relatoria.colombiacompra.gov.co/normativa/decreto-1082-de-2015/): PAA, análisis del sector, estudios previos, documentos del proceso y modalidades reglamentarias.
- [Concepto C-183 de 2025 — estudios previos y análisis del sector](https://relatoria.colombiacompra.gov.co/conceptos/c-183-de-2025/).
- [Concepto C-378 de 2024 — contenido y actualización del PAA](https://relatoria.colombiacompra.gov.co/conceptos/c-378-de-2024/).
- [Concepto C-925 de 2024 — PAA como instrumento estimativo](https://relatoria.colombiacompra.gov.co/conceptos/c-925-de-2024/).
- [Guías de uso SECOP II — Colombia Compra Eficiente](https://operaciones.colombiacompra.gov.co/manuales-guias-y-documentos-tipo/guias-de-uso-del-secop-ii).
- [Guía de documentos tipo — Colombia Compra Eficiente](https://www.colombiacompra.gov.co/archivos/documento/guia-para-la-comprension-e-implementacion-de-los-documentos-tipo).

### Estándares, metodología y datos

- [OCP 2024 — Red flags in public procurement](https://www.open-contracting.org/resources/red-flags-in-public-procurement-a-guide-to-using-data-to-detect-and-mitigate-risks/): 73 indicadores, fórmulas y campos OCDS.
- [PDF entregado por el usuario](../../OCP2024-RedFlagProcurement-1-2.pdf).
- [Referencia OCDS 1.1](https://standard.open-contracting.org/latest/es/schema/reference/): estructura de releases, documentos, fases, partes y campos.
- [SECOP II — datos abiertos](https://www.colombiacompra.gov.co/archivos/app-datos-abiertos/secop-ii).
- [SECOP II — contratos electrónicos](https://www.datos.gov.co/resource/jbjy-vk9h.json).
- [SECOP II — procesos de contratación](https://www.datos.gov.co/resource/p6dx-8zbt.json).
- [SECOP II — documentos y archivos](https://www.datos.gov.co/resource/f8va-cf4m.json).
- [API Croma — guía SECOP](https://docs.usecroma.com/es/guides/colombia/secop): procesos, contratos, modificaciones, oferentes, documentos y lectura de documentos.

## 4. Criterios de A1.3

Cada indicador se evalúa con una escala cualitativa:

- **Pertinencia:** relación con fraude, colusión, direccionamiento, transparencia o eficiencia.
- **Datos disponibles:** `alta` si está en datasets estructurados; `media` si requiere unión, histórico o proxy; `baja` si depende de documentos o datos no publicados.
- **Etapa:** planeación, licitación, adjudicación, contrato o ejecución.
- **Explicabilidad:** facilidad para mostrar fórmula, umbral, comparación y limitaciones.
- **Evidencia:** trazabilidad a campo OCDS, registro SECOP o documento con URL/ID/página.

Estados usados en la matriz:

- **P1:** implementar en el primer prototipo.
- **P2:** implementar después de validar cobertura o construir datos derivados.
- **P3:** mantener como candidato de investigación documental o futura ampliación.
- **No priorizar:** no hay evidencia estructurada suficiente para el alcance actual.

## 5. Matriz normativa por etapa

| Etapa | Obligación o condición esperada | Evidencia esperada | Fuente principal | Uso en el proyecto |
|---|---|---|---|---|
| Planeación | Definir necesidad y finalidad pública | Estudios previos, justificación, objeto | Ley 80, arts. 3 y 25; Decreto 1082, art. 2.2.1.1.2.1.1 | Base para R001, R006, R007, R010 |
| Planeación | Analizar el sector y oferentes | Análisis legal, comercial, financiero, organizacional, técnico y de riesgos | Decreto 1082, art. 2.2.1.1.1.6.1; C-183/2025 | R007, R016, R019, R031 |
| Planeación | Elaborar y actualizar el PAA | Ítem, necesidad, UNSPSC, valor, recursos, modalidad y fecha aproximada | Decreto 1082, arts. 2.2.1.1.1.4.1, .3 y .4; Ley 1474, art. 74 | R001, R012, R052, R055 |
| Planeación | Contar con disponibilidad presupuestal cuando corresponda | CDP, apropiación, presupuesto y documentos del proceso | Ley 80, art. 25.6; Decreto 1082 | R016, R031, R049 |
| Selección | Usar la modalidad procedente | Modalidad, causal, justificación, régimen aplicable | Ley 1150, art. 2; Decreto 1082 | R010, R013, R049, R055 |
| Selección | Garantizar selección objetiva | Factores de escogencia, ponderación, requisitos y evaluación | Ley 1150, art. 5; Ley 80, arts. 24 y 29 | R006, R007, R021, R035, R036, R056 |
| Selección | Establecer reglas claras, completas y proporcionales | Pliego, anexos, especificaciones, criterios, cronograma | Ley 80, art. 24.5; Decreto 1082 | R004, R005, R006, R007, R021 |
| Selección | Garantizar publicidad y libre concurrencia | Aviso, pliego, observaciones, respuestas, ofertas y evaluación | Ley 80, art. 24; Ley 1150, arts. 3 y 8; SECOP | R001, R003, R004, R005, R018, R020 |
| Adjudicación | Motivar la decisión y respetar factores publicados | Informe de evaluación, observaciones, acto de adjudicación | Ley 80, art. 30; Ley 1150, arts. 5 y 9 | R030, R035, R036, R037, R038, R056 |
| Contrato | Perfeccionar y ejecutar con requisitos cumplidos | Contrato, garantías, registro presupuestal, acta de inicio | Ley 80, arts. 40 y 41; Decreto 1082 | R059, R060, R063, R064 |
| Ejecución | Supervisar, pagar y documentar el avance | Informes, actas, facturas, pagos, hitos y entregables | Ley 80, arts. 4, 5, 14, 26 y 53; Decreto 1082 | R067, R068, R069, R073 |
| Modificación | Justificar adiciones, prórrogas y modificaciones | Otrosí, justificación, valor, plazo, acto y publicación | Ley 80, art. 40, par.; Decreto 1082 | R054, R059, R064, R065, R066, R069 |
| Transparencia y datos | Publicar información sin desconocer reservas y protección de datos | Registro SECOP, URL, documento, fecha, clasificación y control de acceso | Ley 1712; Ley 1581; Ley 1150, art. 3 | Todos; especialmente R001, R004, R005, R063 |

## 6. Arquitectura de evidencia recomendada

Cada resultado debe guardar, como mínimo:

```json
{
  "indicator_id": "R018",
  "status": "flagged|not_flagged|not_evaluable",
  "unit_id": "ocds-k50g02-...",
  "formula_version": "1.0",
  "input_fields": {},
  "threshold": {},
  "source": {
    "dataset": "SECOP II",
    "record_id": "...",
    "url": "...",
    "retrieved_at": "..."
  },
  "evidence": [
    {
      "kind": "structured|document",
      "document_id": "...",
      "page": 14,
      "quote": "..."
    }
  ],
  "limitations": []
}
```

La ausencia de un campo debe producir `not_evaluable`, nunca una bandera negativa. Un resultado `flagged` debe conservar la fórmula, el denominador, el grupo de comparación, el umbral y la fuente.

## 7. Documentos para el componente de IA

Sí se pueden localizar y descargar documentos de SECOP II. El conjunto oficial de archivos expone `id_documento`, proceso, contrato, nombre, extensión, tamaño y `url_descarga_documento`. La URL de descarga usa el patrón `community.secop.gov.co/Public/Archive/RetrieveFile/Index?DocumentId=...`.

Croma además documenta:

- `POST /co/secop/documents/v1`: lista documentos por proceso, contrato, nombre o tipo.
- `POST /co/secop/document/v1`: devuelve texto extraído, páginas, estado de extracción y enlace al original o copia.

El pipeline documental debe admitir PDF con texto, PDF escaneado/OCR, formatos no soportados, archivos grandes, CAPTCHA/403 y documentos ausentes. Debe guardar el `document_id`, URL, hash del archivo, fecha de descarga y página de cada cita. La IA debe explicar y citar; no debe convertir una similitud textual en una conclusión jurídica.

## 8. Próximas decisiones pendientes

1. Confirmar con el asesor si el alcance permanece limitado a **licitación pública** o se ampliará a selección abreviada y  contratación directa; varios indicadores OCP solo son comparables dentro de modalidades competitivas.
2. Confirmar la fecha de corte normativa y si la muestra 2024–2025 se evaluará con la norma vigente al momento de cada proceso.
3. Definir si el prototipo usará Croma como fuente de consulta o datos.gov.co como fuente reproducible principal; Croma requiere API key y tiene coste por endpoint documental/live.
4. Validar una muestra manual de procesos para estimar cobertura real de documentos, ofertas individuales, fechas y adendas.
5. No implementar un puntaje compuesto hasta que cada indicador tenga definición de denominador, umbral y tratamiento de `not_evaluable`.
6. Evaluar Cardinal como motor complementario para indicadores OCP compatibles, sin delegarle la calidad SECOP, la selección de población ni la persistencia de evidencia.
