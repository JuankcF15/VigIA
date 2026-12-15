# ADR-003: Los documentos se integran como evidencia auditable del análisis

- **Estado:** Aceptada con restricciones
- **Fecha:** 2026-12-13
- **Ámbito:** documentos, IA y trazabilidad

## Contexto

Varios indicadores OCP no pueden resolverse con los datos estructurados de SECOP. Requieren estudiar pliegos, estudios previos, anexos técnicos, informes de evaluación, observaciones, actos de adjudicación, contratos e informes de ejecución. SECOP expone metadatos y URLs de documentos; Croma documenta endpoints para listar y leer archivos, pero algunos archivos pueden estar escaneados, ser demasiado grandes, no estar disponibles o requerir CAPTCHA/JavaScript.

## Decisión

El sistema tendrá una capa documental separada del motor numérico. La IA se utilizará para apoyar la extracción y explicación de evidencia, no para sustituir las reglas deterministas ni la revisión humana.

Flujo decidido:

```text
Identificar proceso
      ↓
Listar documentos y metadatos
      ↓
Descargar o recuperar texto
      ↓
Aplicar extracción/OCR
      ↓
Guardar hash, fuente y versión
      ↓
Indexar fragmentos con página
      ↓
Calcular o complementar indicadores
      ↓
Mostrar explicación con citas
```

## Metadatos obligatorios

Cada documento procesado deberá conservar, cuando exista:

- `document_id`.
- Proceso y contrato relacionado.
- Nombre y tipo documental.
- Extensión y tamaño.
- URL de origen y URL de copia.
- Fecha de descarga.
- Hash del archivo.
- Estado de extracción: `available`, `scanned`, `unsupported`, `too_large` o equivalente.
- Páginas y fragmentos usados como evidencia.

## Consecuencias

- Los indicadores R001, R005, R006, R007, R010, R020, R021, R037 y R056 pueden tener una vía documental prioritaria.
- La descarga debe ser tolerante a enlaces rotos, límites, CAPTCHA, archivos escaneados y formatos no soportados.
- La interfaz debe indicar cuando una explicación depende de OCR o de una extracción incompleta.
- No se debe almacenar ni mostrar información personal que no sea necesaria para la finalidad del indicador; deben observarse las restricciones de protección de datos.
- El sistema no debe generar una cita que no pueda localizarse en el archivo o fuente original.

## Alternativas descartadas

- Enviar todos los documentos directamente al modelo sin inventario ni hash: impide reproducibilidad.
- Tratar la ausencia de un documento en una respuesta como prueba de que nunca fue publicado: las fuentes pueden ser parciales o estar separadas por etapa.
- Permitir que el modelo invente la fórmula o el umbral de un indicador: los cálculos deben estar definidos y versionados fuera del modelo.

## Evidencia

- Dataset oficial de documentos SECOP II: https://www.datos.gov.co/resource/f8va-cf4m.json
- Documentación Croma SECOP: https://docs.usecroma.com/es/guides/colombia/secop
- Referencia OCDS para documentos: https://standard.open-contracting.org/latest/es/schema/reference/
