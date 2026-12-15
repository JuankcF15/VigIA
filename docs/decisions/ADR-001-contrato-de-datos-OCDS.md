# ADR-001: OCDS como contrato de datos del motor

- **Estado:** Aceptada
- **Fecha:** 2026-12-13
- **Ámbito:** modelo de datos e integración

## Contexto

El motor de análisis de contratación pública necesita representar procesos, ofertas, adjudicaciones, contratos, documentos y etapas del ciclo contractual. La API histórica `api.colombiacompra.gov.co/releases/` no está disponible de forma confiable. Existen fuentes actuales que entregan datos tabulares o JSON normalizado, y existen documentos históricos publicados en formato OCDS `Release`.

## Decisión

El motor utilizará **OCDS como contrato de entrada**, aunque las fuentes externas no entreguen siempre OCDS directamente.

Las integraciones deberán seguir este flujo:

```text
Fuente SECOP / Croma / Datos Abiertos
              ↓
Adaptador y normalización
              ↓
Release OCDS o modelo interno compatible con OCDS
              ↓
Motor de indicadores
```

La fuente original no será expuesta directamente al motor como contrato estable. Los adaptadores conservarán los identificadores y la procedencia de cada dato.

## Reglas derivadas

- El `ocid` debe ser estable y conservar la convención de la publicación colombiana cuando esté disponible, por ejemplo `ocds-k50g02-CO1.BDOS.<id>`.
- Los releases deberán conservar `ocid`, `id`, `date`, `tag`, `parties`, `buyer`, `planning`, `tender`, `awards` y `contracts` cuando estén disponibles.
- Los campos específicos de SECOP que no tengan correspondencia en el núcleo OCDS se conservarán mediante metadatos de procedencia o almacenamiento sidecar durante la primera fase; la adopción de una extensión local queda sujeta a `ADR-006`.
- Un archivo con envoltura `{ "Release": { ... } }` se podrá adaptar extrayendo el objeto interno cuando el motor requiera una release OCDS directa.
- No se afirmará que toda respuesta normalizada de un proveedor externo sea OCDS válido sin validarla contra el esquema correspondiente.

## Alternativas descartadas

- Conectar el motor directamente a la API histórica de releases: no es una dependencia confiable.
- Usar únicamente el esquema tabular de Socrata como contrato del motor: perdería la semántica de etapas y dificultaría la trazabilidad OCDS.
- Hacer que cada indicador conozca los nombres de campos de cada fuente: produciría acoplamiento y duplicación.

## Consecuencias

### Positivas

- El motor queda desacoplado de proveedores concretos.
- Se conserva compatibilidad con releases OCDS históricos.
- Las fuentes nuevas pueden incorporarse mediante adaptadores.
- Las fórmulas de indicadores pueden referenciar campos estandarizados.

### Costes y riesgos

- Será necesario implementar y probar adaptadores.
- No todos los campos OCDS tendrán cobertura en SECOP II.
- La conversión de una fotografía normalizada a releases históricos puede perder eventos intermedios.
- La calidad del resultado dependerá de conservar la procedencia y el momento de consulta.

## Evidencia

- Guía OCP 2024 entregada en `OCP2024-RedFlagProcurement-1-2.pdf`.
- Referencia OCDS: https://standard.open-contracting.org/latest/es/schema/reference/
- Documentación Croma SECOP: https://docs.usecroma.com/es/guides/colombia/secop
- Release OCDS de Colombia revisado durante la conversación.
- Decisiones relacionadas: `ADR-005` y `ADR-006`.
