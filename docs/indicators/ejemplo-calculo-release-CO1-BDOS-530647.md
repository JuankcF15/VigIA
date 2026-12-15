# Ejemplo de cálculo sobre un release OCDS

**Release:** `ocds-k50g02-CO1.BDOS.530647`  
**Proceso:** `CMA-DO-SRT-139-2018`  
**Entidad:** Instituto Nacional de Vías — NIT `800215807`  
**Fuente:** release OCDS proporcionado para el análisis.

## 1. Resumen de datos extraídos

| Campo | Valor |
|---|---:|
| Método | `open` |
| Modalidad | Concurso de méritos abierto |
| Categoría | Servicios |
| UNSPSC principal | `1.81101500` — Ingeniería civil |
| Valor estimado | $251.701.850 COP |
| Valor adjudicado | $251.529.229 COP |
| Valor contractual | $251.529.229 COP |
| Número de oferentes | 11 |
| Inicio de presentación | 2018-09-07 23:13:02 UTC |
| Cierre de presentación | 2018-10-01 15:00:00 UTC |
| Inicio del periodo de adjudicación publicado | 2018-11-06 14:01:00 UTC |
| Inicio del contrato | 2018-11-27 05:00:00 UTC |
| Fin del contrato | 2019-04-28 04:59:00 UTC |
| Número de contratos | 1 |
| Número de adendas publicado | 0 |

## 2. Indicadores calculables o parcialmente calculables

### R018 — Single bid received

**Regla OCP:** marcar un proceso competitivo cuando el número de oferentes es igual a 1.

Datos:

```text
procurementMethod = open
numberOfTenderers = 11
```

Resultado:

```text
11 != 1
R018 = not_flagged
```

**Interpretación:** el proceso no presenta la señal de oferta única. Hay 11 oferentes declarados.

**Limitación:** el campo informa el número publicado, pero no permite verificar con este release cuántas ofertas fueron válidas, rechazadas o retiradas.

---

### R019 — Low number of bidders for item category

Este indicador no se puede resolver con el proceso aislado. Requiere comparar los 11 oferentes con una población comparable:

```text
UNSPSC = 1.81101500
modalidad = Concurso de méritos abierto
comprador = INVIAS
periodo = ventana comparable
```

Resultado:

```text
R019 = not_evaluable_with_single_release
```

Para evaluarlo se necesita calcular, por ejemplo:

```text
11 < promedio_oferentes_de_procesos_comparables
```

No debe compararse con procesos de bienes, contratación directa o entidades sin una estructura de mercado similar.

---

### R031 — Winning bid price very close or higher than estimated price

Valores:

```text
tender_value = 251.701.850 COP
award_value  = 251.529.229 COP
```

Diferencia absoluta:

```text
251.701.850 - 251.529.229 = 172.621 COP
```

Descuento frente al valor estimado:

```text
(251.701.850 - 251.529.229) / 251.701.850 × 100
= 0,06858 %
```

Relación adjudicación / estimado:

```text
251.529.229 / 251.701.850
= 0,999314
= 99,93142 %
```

Resultado:

```text
R031 = posible_señal
```

**Importante:** la guía OCP define que la oferta ganadora muy cercana o superior al estimado puede ser una bandera, pero el umbral debe definirse con contexto y distribución histórica. Si el proyecto adopta provisionalmente un umbral de `>= 99 %`, este proceso sería marcado. Ese umbral no debe presentarse todavía como regla jurídica ni como conclusión de direccionamiento.

Además, el release no contiene las ofertas económicas individuales. Por tanto, no puede saberse si hubo competencia real de precios ni si la oferta ganadora fue la menor.

---

### R059 — Large difference between award value and final contract amount

Valores:

```text
award_value    = 251.529.229 COP
contract_value = 251.529.229 COP
```

Diferencia:

```text
contract_value - award_value = 0 COP
```

Variación porcentual:

```text
(251.529.229 - 251.529.229) / 251.529.229 × 100
= 0 %
```

Resultado:

```text
R059 = not_flagged_at_release_time
```

**Limitación:** no se observan modificaciones en este release, pero la ausencia de modificaciones en una sola entrega no prueba que nunca hayan existido. Debe cruzarse con el dataset histórico de modificaciones del contrato.

---

### R003 — The submission period is too short

Periodo publicado:

```text
2018-09-07 23:13:02 UTC
hasta
2018-10-01 15:00:00 UTC
```

Duración calculada:

```text
23,6576 días
≈ 23 días, 15 horas, 46 minutos y 58 segundos
```

Resultado:

```text
R003 = calculable_but_not_classified
```

Para clasificarlo hace falta el periodo mínimo aplicable al concurso de méritos abierto y la versión normativa vigente en 2018. La fórmula es:

```text
submission_period < minimum_period_for_modality
```

El release sí permite calcular la duración, pero no contiene por sí mismo el umbral jurídico.

---

### R013 — High use of non-competitive methods

El proceso usa:

```text
procurementMethod = open
```

Resultado individual:

```text
R013 = not_applicable_to_this_process
```

R013 es un indicador agregado por comprador. Para INVIAS se necesitaría:

```text
procesos_no_competitivos_de_INVIAS / total_procesos_de_INVIAS
```

Un único proceso abierto no permite calcular la proporción del comprador.

---

### R049 — Direct awards below threshold

El proceso no es contratación directa:

```text
procurementMethod = open
```

Resultado:

```text
R049 = not_applicable
```

---

### R054 y R055 — Adjudicaciones directas y umbrales

El proceso no es directo y el release no contiene modificaciones:

```text
R054 = not_applicable
R055 = not_applicable_to_this_process
```

---

### R060 — Long time between award and contract signature

El release tiene un problema de disponibilidad de datos:

```text
awardPeriod.startDate = 2018-11-06T14:01:00Z
```

Pero no tiene:

```text
awards[].date
contracts[].dateSigned
```

`awardPeriod.startDate` no debe sustituirse automáticamente por `awards[].date`, y `contracts[].period.startDate` no es la fecha de firma.

Resultado:

```text
R060 = not_evaluable
```

No debe calcularse usando el 6 de noviembre como fecha de adjudicación ni el 27 de noviembre como fecha de firma: serían sustituciones semánticamente incorrectas.

## 3. Indicadores documentales posibles

### R001 — Planning documents not available

El release incluye:

```text
planning.rationale
planning.budget
```

Pero no incluye:

```text
planning.documents[]
```

Resultado preliminar:

```text
R001 = possible_missing_planning_documents
```

No debe marcarse automáticamente como incumplimiento. El PAA, estudios previos, análisis del sector y otros documentos podrían estar publicados en otra entrega o en el portal de SECOP.

### R004/R005 — Publicidad y documentos clave

El release incluye únicamente un documento:

```json
{
  "documentType": "tenderNotice",
  "title": "URLProceso",
  "format": "text/html"
}
```

No aparecen en este release documentos identificados como:

```text
tenderNotice
biddingDocuments
technicalSpecifications
evaluationCriteria
```

Resultado:

```text
R004 = no_concluyente
R005 = possible_missing_documents
```

Para confirmar se debe consultar el inventario de documentos del proceso y no solo la lista del release.

### R006/R007/R021/R037/R056

Son potencialmente analizables si se descargan:

- Pliego de condiciones.
- Anexo técnico.
- Informe de evaluación.
- Observaciones.
- Acto de adjudicación.
- Estudios previos.

Este release no contiene el contenido documental suficiente para resolverlos.

## 4. Inconsistencias de calidad detectadas

El bloque `processStatistics` contiene valores duplicados para el mismo indicador y fecha:

| Medida | Valores publicados |
|---|---:|
| `SuppliersInvited` | 99 y 182 |
| `RepliesCount` | 0 y 46 |
| `DistinctSupplierWithReplies` | 0 y 46 |

También existe una tensión entre:

```text
numberOfTenderers = 11
DistinctSupplierWithReplies = 46
```

Esto no debe convertirse directamente en un indicador anticorrupción. Primero debe registrarse como **anomalía de calidad o consistencia del dato**.

Además:

```text
awards[0].status = pending
```

pero existe un contrato con valor y periodo. Esto requiere comprobar si `pending` corresponde al estado de la adjudicación en el momento de publicación o si es una inconsistencia de extracción.

## 5. Resultado consolidado

| Indicador | Resultado | Justificación |
|---|---|---|
| R003 | Calculable, sin clasificar | Periodo = 23,6576 días; falta umbral jurídico |
| R004 | No concluyente | Hay aviso, pero no se verifica disponibilidad durante todo el periodo |
| R005 | Señal preliminar | No aparecen documentos clave en esta entrega; falta inventario total |
| R013 | No aplicable individualmente | Es indicador agregado del comprador; método es abierto |
| R018 | No marcado | 11 oferentes, no 1 |
| R019 | No evaluable | Falta población comparable |
| R026 | No evaluable | No hay proveedores en award; no se informa grupo |
| R031 | Posible señal | Adjudicación = 99,93142 % del estimado |
| R049 | No aplicable | No es contratación directa |
| R054 | No aplicable | No es contratación directa y no hay modificaciones publicadas |
| R055 | No evaluable en el proceso | Requiere serie de contratos del comprador/proveedor |
| R059 | No marcado en esta entrega | Diferencia award-contrato = 0 COP |
| R060 | No evaluable | Falta `award.date` y `contracts.dateSigned` |

## 6. Salida que debería recibir el motor

```json
{
  "ocid": "ocds-k50g02-CO1.BDOS.530647",
  "results": [
    {
      "indicator_id": "R018",
      "status": "not_flagged",
      "value": 11,
      "rule": "numberOfTenderers == 1",
      "evidence": ["Release.tender.numberOfTenderers"]
    },
    {
      "indicator_id": "R031",
      "status": "flagged_preliminary",
      "value": 0.9993141846,
      "threshold": 0.99,
      "evidence": [
        "Release.tender.value.amount",
        "Release.awards[0].value.amount"
      ],
      "limitations": [
        "El umbral 0.99 es provisional",
        "No están disponibles las ofertas individuales"
      ]
    },
    {
      "indicator_id": "R060",
      "status": "not_evaluable",
      "missing_fields": [
        "awards[].date",
        "contracts[].dateSigned"
      ]
    },
    {
      "indicator_id": "DATA_QUALITY_STATISTICS_DUPLICATED",
      "status": "quality_issue",
      "evidence": ["Release.processStatistics"]
    }
  ]
}
```

## 7. Conclusión del ejemplo

Este release permite demostrar que el motor no debe producir una única etiqueta de “riesgo”. Debe producir, como mínimo:

1. Indicadores calculados y no marcados.
2. Indicadores calculados y marcados preliminarmente.
3. Indicadores no evaluables por falta de campos.
4. Indicadores que requieren comparación con una población.
5. Problemas de calidad del dato.
6. Evidencia y limitaciones.

En este caso, la señal principal es **R031**, porque el valor adjudicado representa el `99,93142 %` del presupuesto estimado. Sin embargo, esa señal por sí sola no indica direccionamiento ni irregularidad. Debe compararse con otros procesos de INVIAS, la misma categoría UNSPSC y la misma modalidad, y revisarse el informe de evaluación y las ofertas económicas.
