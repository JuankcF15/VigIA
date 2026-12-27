use application::{
    AmendmentSource, BidSource, ContractSource, DocumentSource, ExecutionSource, PaaSource,
    PaymentSource, ProcessSource, SourceError, TendererSource,
};
use async_trait::async_trait;
use domain::{
    RawSecopAmendment, RawSecopBid, RawSecopContract, RawSecopDocument, RawSecopExecution,
    RawSecopPaa, RawSecopPayment, RawSecopProcess, RawSecopTenderer,
};

use super::{SocrataClient, source_error};

#[async_trait]
impl ProcessSource for SocrataClient {
    async fn fetch_page(
        &self,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<RawSecopProcess>, SourceError> {
        self.fetch_processes_page(offset, limit)
            .await
            .map_err(source_error)
    }

    async fn fetch_by_id(&self, process_id: &str) -> Result<Option<RawSecopProcess>, SourceError> {
        self.fetch_process_by_id(process_id)
            .await
            .map_err(source_error)
    }

    async fn fetch_for_portfolios(
        &self,
        portfolio_ids: &[String],
    ) -> Result<Vec<RawSecopProcess>, SourceError> {
        self.fetch_processes_for_portfolios(portfolio_ids)
            .await
            .map_err(source_error)
    }
}

#[async_trait]
impl BidSource for SocrataClient {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopBid>, SourceError> {
        self.fetch_bids_for_processes(process_ids)
            .await
            .map_err(source_error)
    }
}

#[async_trait]
impl ExecutionSource for SocrataClient {
    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopExecution>, SourceError> {
        self.fetch_execution_for_contracts(contract_ids)
            .await
            .map_err(source_error)
    }
}

#[async_trait]
impl PaymentSource for SocrataClient {
    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopPayment>, SourceError> {
        self.fetch_payments_for_contracts(contract_ids)
            .await
            .map_err(source_error)
    }
}

#[async_trait]
impl PaaSource for SocrataClient {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopPaa>, SourceError> {
        self.fetch_paa_for_processes(process_ids)
            .await
            .map_err(source_error)
    }

    async fn fetch_for_process_contexts(
        &self,
        processes: &[RawSecopProcess],
    ) -> Result<Vec<RawSecopPaa>, SourceError> {
        self.fetch_paa_for_process_contexts(processes)
            .await
            .map_err(source_error)
    }

    async fn fetch_for_process_context(
        &self,
        process: &RawSecopProcess,
    ) -> Result<Vec<RawSecopPaa>, SourceError> {
        self.fetch_paa_for_process_context(process)
            .await
            .map_err(source_error)
    }
}

#[async_trait]
impl ContractSource for SocrataClient {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopContract>, SourceError> {
        self.fetch_contracts_for_processes(process_ids)
            .await
            .map_err(source_error)
    }
}

#[async_trait]
impl TendererSource for SocrataClient {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopTenderer>, SourceError> {
        self.fetch_tenderers_for_processes(process_ids)
            .await
            .map_err(source_error)
    }
}

#[async_trait]
impl AmendmentSource for SocrataClient {
    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopAmendment>, SourceError> {
        self.fetch_amendments_for_contracts(contract_ids)
            .await
            .map_err(source_error)
    }
}

#[async_trait]
impl DocumentSource for SocrataClient {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SourceError> {
        self.fetch_documents_for_processes(process_ids)
            .await
            .map_err(source_error)
    }

    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SourceError> {
        self.fetch_documents_for_contracts(contract_ids)
            .await
            .map_err(source_error)
    }
}
