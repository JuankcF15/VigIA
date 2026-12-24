use std::collections::HashMap;

use domain::{RawSecopAmendment, RawSecopBid, RawSecopDocument};

use super::SocrataClientError;

pub(super) fn deduplicate_bids(rows: Vec<RawSecopBid>) -> Vec<RawSecopBid> {
    let mut merged = HashMap::new();
    for row in rows {
        let key = row.identificador_de_la_oferta.clone().unwrap_or_else(|| {
            format!(
                "{}|{}|{}|{}",
                row.id_del_proceso_de_compra.as_deref().unwrap_or_default(),
                row.referencia_de_la_oferta.as_deref().unwrap_or_default(),
                row.nombre_proveedor.as_deref().unwrap_or_default(),
                row.valor_de_la_oferta
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
            )
        });
        merged.entry(key).or_insert(row);
    }
    merged.into_values().collect()
}

pub(super) fn deduplicate_amendments(
    rows: Vec<RawSecopAmendment>,
) -> Result<Vec<RawSecopAmendment>, SocrataClientError> {
    let mut merged = HashMap::new();
    for row in rows {
        let key = row
            .identificador_modificacion
            .clone()
            .or_else(|| row.identificador.clone())
            .unwrap_or_else(|| {
                format!(
                    "{}|{}|{}|{}",
                    row.id_contrato.as_deref().unwrap_or_default(),
                    row.tipo.as_deref().unwrap_or_default(),
                    row.fecharegistro.as_deref().unwrap_or_default(),
                    row.descripcion.as_deref().unwrap_or_default()
                )
            });
        if let Some(existing) = merged.get_mut(&key) {
            merge_amendment(existing, row);
        } else {
            merged.insert(key, row);
        }
    }
    Ok(merged.into_values().collect())
}

fn merge_amendment(existing: &mut RawSecopAmendment, incoming: RawSecopAmendment) {
    existing.identificador_modificacion = existing
        .identificador_modificacion
        .take()
        .or(incoming.identificador_modificacion);
    existing.id_contrato = existing.id_contrato.take().or(incoming.id_contrato);
    existing.tipo = existing.tipo.take().or(incoming.tipo);
    existing.descripcion = existing.descripcion.take().or(incoming.descripcion);
    existing.fecharegistro = existing.fecharegistro.take().or(incoming.fecharegistro);
    existing.fecha_de_carga = existing.fecha_de_carga.take().or(incoming.fecha_de_carga);
    existing.valor_modificacion = existing.valor_modificacion.or(incoming.valor_modificacion);
    existing.dias_extendidos = existing.dias_extendidos.or(incoming.dias_extendidos);
    existing.fecha_inicio_contrato = existing
        .fecha_inicio_contrato
        .take()
        .or(incoming.fecha_inicio_contrato);
    existing.fecha_fin_contrato = existing
        .fecha_fin_contrato
        .take()
        .or(incoming.fecha_fin_contrato);
    existing.fecha_de_aprobacion = existing
        .fecha_de_aprobacion
        .take()
        .or(incoming.fecha_de_aprobacion);
    existing.fecha_version = existing.fecha_version.take().or(incoming.fecha_version);
    existing.estado_modificacion = existing
        .estado_modificacion
        .take()
        .or(incoming.estado_modificacion);
}

pub(super) fn deduplicate_documents(
    rows: Vec<RawSecopDocument>,
) -> Result<Vec<RawSecopDocument>, SocrataClientError> {
    let mut merged = HashMap::new();
    for row in rows {
        let key = row.id_documento.clone().unwrap_or_else(|| {
            format!(
                "{}|{}|{}|{}|{}",
                row.proceso.as_deref().unwrap_or_default(),
                row.n_mero_de_contrato.as_deref().unwrap_or_default(),
                row.nombre_archivo.as_deref().unwrap_or_default(),
                row.tamanno_archivo
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
                row.url_descarga_documento
                    .as_ref()
                    .map(|url| url.as_str())
                    .unwrap_or_default()
            )
        });
        if let Some(existing) = merged.get_mut(&key) {
            merge_document(existing, row);
        } else {
            merged.insert(key, row);
        }
    }
    Ok(merged.into_values().collect())
}

fn merge_document(existing: &mut RawSecopDocument, incoming: RawSecopDocument) {
    existing.proceso = existing.proceso.take().or(incoming.proceso);
    existing.n_mero_de_contrato = existing
        .n_mero_de_contrato
        .take()
        .or(incoming.n_mero_de_contrato);
    existing.nombre_archivo = existing.nombre_archivo.take().or(incoming.nombre_archivo);
    existing.tamanno_archivo = existing.tamanno_archivo.or(incoming.tamanno_archivo);
    existing.extensi_n = existing.extensi_n.take().or(incoming.extensi_n);
    existing.descripci_n = existing.descripci_n.take().or(incoming.descripci_n);
    existing.fecha_carga = existing.fecha_carga.take().or(incoming.fecha_carga);
    existing.entidad = existing.entidad.take().or(incoming.entidad);
    existing.nit_entidad = existing.nit_entidad.take().or(incoming.nit_entidad);
    existing.url_descarga_documento = existing
        .url_descarga_documento
        .take()
        .or(incoming.url_descarga_documento);
}
