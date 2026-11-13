use edgehog_store::models::containers::network_options::NetworkOptionsStatus;

use crate::properties::network_options::{AvailableNetworkOptions, AvailableNetworkOptionsStatus};
use crate::properties::{AvailableProp, Client};

use super::{Context, Resource, Result};

#[derive(Debug, Default)]
pub(crate) struct NetworkOptionsResource;

impl<D> Resource<D> for NetworkOptionsResource
where
    D: Client + Send + Sync + 'static,
{
    async fn publish(ctx: &mut Context<'_, D>) -> Result<()> {
        AvailableNetworkOptions::new(&ctx.id)
            .send(ctx.device, AvailableNetworkOptionsStatus::Present)
            .await?;
        ctx.store
            .update_network_options_status(ctx.id, NetworkOptionsStatus::Published)
            .await?;

        Ok(())
    }

    async fn unset(ctx: &mut Context<'_, D>) -> Result<()> {
        AvailableNetworkOptions::new(&ctx.id)
            .unset(ctx.device)
            .await?;

        ctx.store.delete_network_options(ctx.id).await?;

        Ok(())
    }
}
