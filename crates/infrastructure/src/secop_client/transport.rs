use std::collections::HashSet;

use reqwest::Request;
use reqwest::header::HeaderValue;
use serde::de::DeserializeOwned;

use super::{
    MAX_PAGE_SIZE, MAX_RELATED_IDS_PER_QUERY, MAX_RESPONSE_BYTES, SocrataClient, SocrataClientError,
};

impl SocrataClient {
    pub(super) async fn send_json<T: DeserializeOwned>(
        &self,
        request: Request,
    ) -> Result<T, SocrataClientError> {
        let body = self.send(request).await?;
        serde_json::from_slice(&body).map_err(SocrataClientError::Json)
    }

    async fn send(&self, request: Request) -> Result<Vec<u8>, SocrataClientError> {
        let response = self
            .http
            .execute(request)
            .await
            .map_err(SocrataClientError::Request)?;
        let status = response.status();
        let body = response
            .bytes()
            .await
            .map_err(SocrataClientError::Request)?
            .to_vec();

        if body.len() > MAX_RESPONSE_BYTES {
            return Err(SocrataClientError::ResponseTooLarge);
        }
        if !status.is_success() {
            return Err(SocrataClientError::HttpStatus {
                status: status.as_u16(),
            });
        }

        Ok(body)
    }

    pub(super) fn build_page_request(
        &self,
        dataset_id: &str,
        order: &str,
        offset: u64,
        limit: u32,
    ) -> Result<Request, SocrataClientError> {
        if limit == 0 || limit > MAX_PAGE_SIZE {
            return Err(SocrataClientError::InvalidLimit { limit });
        }

        self.build_request(
            dataset_id,
            &[
                ("$limit".to_owned(), limit.to_string()),
                ("$offset".to_owned(), offset.to_string()),
                ("$order".to_owned(), order.to_owned()),
            ],
        )
    }

    pub(super) fn build_related_request(
        &self,
        dataset_id: &str,
        order: &str,
        where_clause: &str,
        offset: u64,
    ) -> Result<Request, SocrataClientError> {
        self.build_request(
            dataset_id,
            &[
                ("$limit".to_owned(), MAX_PAGE_SIZE.to_string()),
                ("$offset".to_owned(), offset.to_string()),
                ("$order".to_owned(), order.to_owned()),
                ("$where".to_owned(), where_clause.to_owned()),
            ],
        )
    }

    pub(super) fn build_request(
        &self,
        dataset_id: &str,
        query: &[(String, String)],
    ) -> Result<Request, SocrataClientError> {
        let url = format!(
            "{}/resource/{dataset_id}.json",
            self.config.base_url().trim_end_matches('/')
        );
        let token = HeaderValue::from_str(self.config.app_token())
            .map_err(|_| SocrataClientError::InvalidTokenHeader)?;

        self.http
            .get(url)
            .header("X-App-Token", token)
            .query(query)
            .build()
            .map_err(SocrataClientError::Request)
    }
}

pub(super) async fn fetch_related_rows<T: DeserializeOwned>(
    client: &SocrataClient,
    dataset_id: &str,
    field: &str,
    order: &str,
    ids: &[String],
) -> Result<Vec<T>, SocrataClientError> {
    let ids = unique_non_empty(ids);
    let mut rows = Vec::new();
    for chunk in ids.chunks(MAX_RELATED_IDS_PER_QUERY) {
        rows.extend(
            fetch_related_rows_with_where(client, dataset_id, order, soql_in_clause(field, chunk))
                .await?,
        );
    }
    Ok(rows)
}

pub(super) async fn fetch_related_rows_like<T: DeserializeOwned>(
    client: &SocrataClient,
    dataset_id: &str,
    field: &str,
    order: &str,
    ids: &[String],
) -> Result<Vec<T>, SocrataClientError> {
    let ids = unique_non_empty(ids);
    let mut rows = Vec::new();
    for chunk in ids.chunks(MAX_RELATED_IDS_PER_QUERY) {
        rows.extend(
            fetch_related_rows_with_where(
                client,
                dataset_id,
                order,
                soql_like_clause(field, chunk),
            )
            .await?,
        );
    }
    Ok(rows)
}

pub(super) async fn fetch_related_rows_with_where<T: DeserializeOwned>(
    client: &SocrataClient,
    dataset_id: &str,
    order: &str,
    where_clause: String,
) -> Result<Vec<T>, SocrataClientError> {
    let mut rows = Vec::new();
    let mut offset = 0_u64;

    loop {
        let request = client.build_related_request(dataset_id, order, &where_clause, offset)?;
        let page = client.send_json::<Vec<T>>(request).await?;
        let page_len = page.len();
        rows.extend(page);

        if page_len < MAX_PAGE_SIZE as usize {
            break;
        }
        offset = offset.saturating_add(page_len as u64);
    }

    Ok(rows)
}

pub(super) fn unique_non_empty(values: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .filter(|value| seen.insert((*value).to_owned()))
        .map(str::to_owned)
        .collect()
}

pub(super) fn soql_equal(field: &str, value: &str) -> String {
    format!("{field} = '{}'", value.replace('\'', "''"))
}

fn soql_in_clause(field: &str, ids: &[String]) -> String {
    let values = ids
        .iter()
        .map(|value| format!("'{}'", value.replace('\'', "''")))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{field} in ({values})")
}

fn soql_like_clause(field: &str, ids: &[String]) -> String {
    ids.iter()
        .map(|value| {
            format!(
                "{field} like '%{}%'",
                value.replace('\\', "\\\\").replace('\'', "''")
            )
        })
        .collect::<Vec<_>>()
        .join(" OR ")
}

pub(super) fn soql_paa_context_clause(nit: &str, year: u32, values: &[String]) -> String {
    format!(
        "{} AND annio = {year} AND ({})",
        soql_equal("nit_entidad", nit),
        soql_like_clause("procesos_relacionados", values),
    )
}
