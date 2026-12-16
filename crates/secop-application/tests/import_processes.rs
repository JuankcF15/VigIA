use secop_application::import_processes::build_process_package;
use serde_json::json;

#[test]
fn combines_valid_rows_and_reports_rejected_rows() {
    let rows = vec![
        json!({
            "id_del_proceso": "P-1",
            "id_del_portafolio": "B-1",
            "entidad": "Entidad 1",
            "nit_entidad": "900123456",
            "nombre_del_procedimiento": "Compra 1",
            "fecha_de_publicacion_del": "2026-01-01"
        }),
        json!({
            "entidad": "Entidad sin identificador",
            "nit_entidad": "900123456",
            "nombre_del_procedimiento": "Compra inválida",
            "fecha_de_publicacion_del": "2026-01-01"
        }),
    ];

    let import = build_process_package(&rows).expect("one valid row should be enough");

    assert_eq!(import.package["version"], "1.1");
    assert_eq!(import.package["releases"].as_array().unwrap().len(), 1);
    assert_eq!(import.rejections.len(), 1);
    assert_eq!(import.rejections[0].row_index, 1);
}

#[test]
fn rejects_an_empty_page_without_creating_an_invalid_package() {
    let error = build_process_package(&[]).expect_err("empty pages should be rejected");

    assert!(error.to_string().contains("no process rows"));
}

#[test]
fn rejects_a_page_when_all_rows_are_invalid() {
    let rows = vec![json!({"entidad": "Sin proceso"})];

    let error = build_process_package(&rows).expect_err("invalid pages should be rejected");

    assert!(error.to_string().contains("no valid process rows"));
}
