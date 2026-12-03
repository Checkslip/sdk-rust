use serde::Deserialize;

use crate::client::Client;
use crate::error::Result;
use crate::models::{SupportedBank, SupportedWallet};

/// Banks Checkslip can look up transfers with. Get one from
/// [`Client::banks`].
#[derive(Debug, Clone)]
pub struct Banks {
    client: Client,
}

#[derive(Deserialize)]
struct BankList {
    items: Vec<SupportedBank>,
}

#[derive(Deserialize)]
struct WalletList {
    // The field is optional in the contract, and `serde(default)` turns a
    // missing one into an empty list on purpose rather than into an error:
    // this SDK ships only after the deploy that added the field, so to a
    // customer "absent" and "none" are the same answer. Do not make this an
    // `Option`. If the field ever becomes conditional — per package, say —
    // then "An empty list means no wallet can be looked up" on `wallets`
    // stops being true and has to change with it.
    #[serde(default)]
    wallets: Vec<SupportedWallet>,
}

impl Banks {
    pub(crate) fn new(client: Client) -> Self {
        Banks { client }
    }

    /// The banks Checkslip supports, with how far back each one lets us look.
    ///
    /// The API wraps the list in an object that also carries the wallets we
    /// can look up. `list` hands back the banks only; read the wallets with
    /// [`wallets`](Banks::wallets).
    pub async fn list(&self) -> Result<Vec<SupportedBank>> {
        let body: BankList = self.client.get_json(&["api", "banks"], Vec::new()).await?;
        Ok(body.items)
    }

    /// The wallets whose transfers we can look up, listed apart from the
    /// banks.
    ///
    /// For a wallet, only a transfer from one wallet to another is looked up;
    /// a wallet slip of any other kind answers `INVALID_QR`.
    ///
    /// An empty list means no wallet can be looked up.
    pub async fn wallets(&self) -> Result<Vec<SupportedWallet>> {
        let body: WalletList = self.client.get_json(&["api", "banks"], Vec::new()).await?;
        Ok(body.wallets)
    }
}
