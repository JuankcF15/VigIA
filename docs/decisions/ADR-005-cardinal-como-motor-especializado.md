# ADR-005: Cardinal como motor especializado detrás de un adaptador

- **Estado:** Aceptada
- **Fecha:** 2026-12-13
- **Ámbito:** arquitectura de indicadores e integración de dependencias

## Contexto

`cardinal-rs` es una librería y CLI de Open Contracting Partnership para calcular indicadores y red flags sobre datos OCDS. Está implementada en Rust y cubre un subconjunto importante de los indicadores priorizados por VigIA, especialmente señales basadas en ofertas y distribuciones estadísticas.

Sin embargo, Cardinal no cubre todo el catálogo de VigIA. No incluye, entre otros, varios indicadores sobre compradores, valores adjudicados, modificaciones contractuales, documentos, reglas normativas o evidencia documental. Además, su salida está orientada a valores numéricos agrupados por `OCID`, `Buyer`, `ProcuringEntity` y `Tenderer`, mientras que VigIA necesita resultados explicables con estados, evidencia, datos faltantes, limitaciones, umbrales y procedencia.

Cardinal también tiene decisiones propias sobre normalización OCDS, estados, exclusiones, configuración, agregación estadística y evolución de su API.

## Decisión

VigIA utilizará Cardinal como **motor especializado y reemplazable**, integrado mediante un adaptador propio. Cardinal no será el modelo de dominio de VigIA ni la base sobre la que se construirá todo el motor.

La arquitectura conceptual será:

```text
OCDS normalizado
       ↓
Población de evaluación
       ↓
Orquestador de indicadores de VigIA
       ├── CardinalEngine
       ├── NativeEngine
       ├── DocumentEngine
       └── QualityEngine
       ↓
Resultados VigIA con evidencia y provenance
```

El adaptador de Cardinal será responsable de:

- construir la entrada OCDS/JSONL que Cardinal espera;
- configurar y ejecutar los indicadores seleccionados;
- traducir la salida de Cardinal al contrato de resultados de VigIA;
- conservar la configuración, versión y metadatos estadísticos usados;
- registrar procesos omitidos, datos inválidos y limitaciones;
- evitar que los tipos y formatos internos de Cardinal se propaguen al dominio de VigIA.

La dependencia de Cardinal deberá fijarse a una versión o commit verificable. Si se usa la dependencia Rust directamente, se deshabilitarán las features innecesarias de Python cuando sea posible. Durante el prototipo se podrá usar el CLI como baseline de comparación, pero la integración de producción preferida será mediante la API Rust detrás del adaptador.

## Reglas derivadas

- Los resultados de Cardinal deben convertirse a `IndicatorResult` de VigIA.
- El adaptador no debe convertir automáticamente una ausencia de resultado en `not_flagged`; debe distinguir entre no marcado, no evaluable, no aplicable y resultado omitido.
- Los indicadores que requieren una población —por ejemplo, ratios, cuartiles o fences— se ejecutarán sobre poblaciones explícitas, no invocando Cardinal de forma aislada por proceso.
- Las reglas propias de Colombia y los indicadores no cubiertos por Cardinal se implementarán en motores nativos de VigIA.
- La etapa `prepare` de Cardinal no se tratará como una transformación transparente: cualquier corrección deberá conservar relación con el dato original y su provenance.
- No se hará un fork de Cardinal como estrategia inicial.
- Un fork solo podrá evaluarse posteriormente si existe una necesidad generalizable, una política explícita de sincronización con upstream y una decisión nueva que justifique el coste de mantenimiento.

## Alternativas descartadas

### Construir todo VigIA directamente sobre Cardinal

Se descarta porque acoplaría el dominio, la persistencia y la interfaz de VigIA a un catálogo, formato de salida y ciclo de evolución que no cubren todas las necesidades del proyecto.

### Modificar Cardinal para incluir todos los indicadores de VigIA

Se descarta como estrategia inicial porque mezclaría indicadores estadísticos OCDS, reglas normativas colombianas, análisis documental y controles de calidad con objetivos distintos. También convertiría cambios locales en un fork difícil de mantener.

### Implementar nuevamente desde cero los indicadores ya cubiertos

Se descarta para la primera fase porque duplicaría cálculos ya probados y dificultaría comparar resultados con una implementación de referencia de OCP.

### Usar únicamente el CLI de Cardinal en producción

Se descarta como arquitectura definitiva por el coste de serialización, el manejo limitado de errores por proceso y la dificultad para coordinar poblaciones y provenance. Puede conservarse como mecanismo de validación durante el piloto.

## Consecuencias

### Positivas

- Se reutiliza una implementación Rust existente y probada.
- VigIA mantiene control sobre su modelo de resultados y evidencia.
- Los indicadores nativos, documentales y de calidad pueden evolucionar independientemente.
- Es posible comparar Cardinal con implementaciones nativas durante una migración o calibración.
- El reemplazo futuro de Cardinal queda limitado al adaptador.

### Costes y riesgos

- Será necesario implementar y mantener un adaptador.
- Habrá que crear fixtures de equivalencia entre Cardinal y VigIA.
- Las diferencias de cobertura y semántica entre Cardinal, SECOP y VigIA deben documentarse.
- La API de Cardinal puede cambiar; la versión utilizada debe quedar fijada y probada.

## Relación con otras decisiones

- `ADR-001` establece OCDS como contrato de entrada y adaptadores por fuente.
- `ADR-002` establece que los indicadores son señales explicables, no conclusiones jurídicas.
- `ADR-003` separa el componente documental y la IA del motor numérico.
- `ADR-006` define cómo se adoptan las extensiones OCDS que alimentan este motor.

## Evidencia

- Repositorio Cardinal: https://github.com/open-contracting/cardinal-rs
- Documentación Cardinal: https://cardinal.readthedocs.io/
- Código y API revisados en la versión publicada en la fecha de esta decisión.
- Catálogo priorizado de VigIA: `docs/indicators/A1.3-catalogo-priorizado.csv`.
