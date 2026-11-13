use crate::{
    conversions::SqlUuid,
    models::{ExistsFilterById, QueryModel},
    schema::containers::network_options,
};
use bollard::errors::Error;
use bollard::models::{EndpointIpamConfig, EndpointSettings};
use diesel::sql_types::Integer;
use diesel::{
    Insertable, Queryable, Selectable,
    backend::Backend,
    deserialize::{FromSql, FromSqlRow},
    dsl::exists,
    expression::AsExpression,
    prelude::Associations,
    select,
    serialize::{IsNull, ToSql},
    sql_types::SmallInt,
    sqlite::Sqlite,
};
use std::fmt::Display;

pub fn deserialize_string_vec(
    value: Option<&str>,
) -> std::result::Result<Option<Vec<String>>, Error> {
    value
        .map(serde_json::from_str)
        .transpose()
        .map_err(|err| Error::JsonSerdeError { err: (err) })
}

/// Status of a network options.
#[repr(u8)]
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, FromSqlRow, AsExpression,
)]
#[diesel(sql_type = Integer)]
pub enum NetworkOptionsStatus {
    /// Received from Edgehog.
    #[default]
    Received = 0,
    /// The network options were acknowledged
    Published = 1,
    /// The network options are missing in the db.
    Missing = 2,
}

impl Display for NetworkOptionsStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NetworkOptionsStatus::Received => write!(f, "Received"),
            NetworkOptionsStatus::Published => write!(f, "Published"),
            NetworkOptionsStatus::Missing => write!(f, "Missing"),
        }
    }
}

impl From<NetworkOptionsStatus> for i32 {
    fn from(value: NetworkOptionsStatus) -> Self {
        (value as u8).into()
    }
}

impl TryFrom<i32> for NetworkOptionsStatus {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(NetworkOptionsStatus::Received),
            1 => Ok(NetworkOptionsStatus::Published),
            2 => Ok(NetworkOptionsStatus::Missing),
            _ => Err(format!("unrecognized status value {value}")),
        }
    }
}

impl FromSql<Integer, Sqlite> for NetworkOptionsStatus {
    fn from_sql(bytes: <Sqlite as Backend>::RawValue<'_>) -> diesel::deserialize::Result<Self> {
        let value = i32::from_sql(bytes)?;

        Self::try_from(value).map_err(Into::into)
    }
}

impl ToSql<Integer, Sqlite> for NetworkOptionsStatus {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
    ) -> diesel::serialize::Result {
        let val = i32::from(*self);

        out.set_value(val);

        Ok(IsNull::No)
    }
}

/// A list of requests for devices to be sent to device drivers.
#[derive(Debug, Clone, Insertable, Queryable, Selectable, PartialEq, Eq)]
#[diesel(table_name = crate::schema::containers::network_options)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(treat_none_as_default_value = false)]
pub struct NetworkOptions {
    /// Unique id for the network options request.
    pub id: SqlUuid,
    /// The id of the container to which these network options apply.
    pub container_id: SqlUuid,
    /// The id of the network to connect with the container.
    pub network_id: SqlUuid,
    /// The network options status.
    pub status: NetworkOptionsStatus,
    /// IPv4 address for the endpoint's IPAM configuration.
    pub ipv4_address: Option<String>,
    /// IPv6 address for the endpoint's IPAM configuration.
    pub ipv6_address: Option<String>,
    /// List of link-local IP addresses for the endpoint's IPAM configuration.
    pub link_local_ips: Option<String>,
    /// List of links for the endpoint.
    pub links: Option<String>,
    /// MAC address for the endpoint on this network.
    pub mac_address: Option<String>,
    /// List of network aliases for the endpoint.
    pub aliases: Option<String>,
    /// Keys for the mapping of driver options and values in `driverOptValues`.
    /// Values for the mapping of driver options and values in `driverOptKeys`.
    pub driver_opt_keys: Option<String>,
    /// This property determines which endpoint will provide the default gateway for a container.
    pub driver_opt_values: Option<String>,
    /// Gateway address for this network.
    pub gw_priority: Option<i64>,
    /// IPv4 address.
    pub gateway: Option<String>,
    /// Set IP address
    pub ip_address: Option<String>,
    /// Mask length of the IPv4 address.
    pub ip_prefix_len: Option<i32>,
    /// IPv6 gateway address.
    pub ipv6_gateway: Option<String>,
    /// Global IPv6 address.
    pub global_ipv6_address: Option<String>,
    /// Mask length of the global IPv6 address.
    pub global_ipv6_prefix_len: Option<i64>,
    /// List of all DNS names an endpoint has on a specific network.
    pub dns_names: Option<String>,
}

impl QueryModel for NetworkOptions {
    type Table = network_options::table;

    type Id = network_options::id;

    type ExistsQuery<'a> = ExistsFilterById<'a, Self::Table, Self::Id>;

    fn exists(id: &SqlUuid) -> Self::ExistsQuery<'_> {
        select(exists(Self::find_id(id)))
    }
}

impl From<NetworkOptions> for EndpointSettings {
    fn from(
        NetworkOptions {
            id,
            container_id,
            network_id,
            status,
            ipv4_address,
            ipv6_address,

            link_local_ips,

            links,

            mac_address,

            aliases,

            driver_opt_keys,

            driver_opt_values,

            gw_priority,

            gateway,
            ip_address,

            ip_prefix_len,

            ipv6_gateway,

            global_ipv6_address,

            global_ipv6_prefix_len,

            dns_names,
        }: NetworkOptions,
    ) -> Self {
        Self {
            ipam_config: Some(EndpointIpamConfig {
                ipv4_address,
                ipv6_address,
                link_local_ips: match deserialize_string_vec(link_local_ips.as_deref()) {
                    Ok(vec) => vec,
                    Err(_) => None,
                },
            }),
            links: match deserialize_string_vec(links.as_deref()) {
                Ok(vec) => vec,
                Err(_) => None,
            },
            mac_address,
            aliases: match deserialize_string_vec(aliases.as_deref()) {
                Ok(vec) => vec,
                Err(_) => None,
            },
            driver_opts: {
                let keys = match deserialize_string_vec(driver_opt_keys.as_deref()) {
                    Ok(vec) => vec,
                    Err(_) => None,
                };
                let values = match deserialize_string_vec(driver_opt_values.as_deref()) {
                    Ok(vec) => vec,
                    Err(_) => None,
                };
                keys.zip(values)
                    .map(|(keys, values)| keys.into_iter().zip(values).collect())
            },
            gw_priority,
            network_id: Some(network_id.to_string()),
            endpoint_id: None,
            gateway,
            ip_address: None,
            ip_prefix_len: ip_prefix_len.map(|v| v as i64),
            ipv6_gateway,
            global_ipv6_address,
            global_ipv6_prefix_len,
            dns_names: match deserialize_string_vec(dns_names.as_deref()) {
                Ok(vec) => vec,
                Err(_) => None,
            },
        }
    }
}

// /// Network options device id.
// #[derive(Debug, Clone, Insertable, Queryable, Associations, Selectable, PartialEq, Eq)]
// #[diesel(table_name = crate::schema::containers::network_options_device_ids)]
// #[diesel(belongs_to(NetworkOptions))]
// #[diesel(check_for_backend(diesel::sqlite::Sqlite))]
// #[diesel(treat_none_as_default_value = false)]
// pub struct DeviceRequestDeviceId {
//     /// Id of the device request.
//     pub network_options_id: SqlUuid,
//     /// Id of the device
//     pub device_id: String,
// }

// /// Device request capabilities.
// ///
// /// A list of capabilities; an OR list of AND lists of capabilities.
// #[derive(Debug, Clone, Insertable, Queryable, Associations, Selectable, PartialEq, Eq)]
// #[diesel(table_name = crate::schema::containers::device_requests_capabilities)]
// #[diesel(belongs_to(DeviceRequest))]
// #[diesel(check_for_backend(diesel::sqlite::Sqlite))]
// #[diesel(treat_none_as_default_value = false)]
// pub struct DeviceRequestCapability {
//     /// Id of the device request.
//     pub device_request_id: SqlUuid,
//     /// Index of the OR list of capabilities.
//     pub idx: i32,
//     /// Capability value.
//     pub capability: String,
// }

// /// Driver-specific options, specified as a key/value pairs.
// ///
// /// These options are passed directly to the driver.
// #[derive(Debug, Clone, Insertable, Queryable, Associations, Selectable, PartialEq, Eq)]
// #[diesel(table_name = crate::schema::containers::device_requests_options)]
// #[diesel(belongs_to(DeviceRequest))]
// #[diesel(check_for_backend(diesel::sqlite::Sqlite))]
// #[diesel(treat_none_as_default_value = false)]
// pub struct DeviceRequestOption {
//     /// Id of the device request.
//     pub device_request_id: SqlUuid,
//     /// Name of the option
//     pub name: String,
//     /// Option value.
//     pub value: String,
// }

// impl Display for DeviceRequestStatus {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         match self {
//             DeviceRequestStatus::Received => write!(f, "Received"),
//             DeviceRequestStatus::Published => write!(f, "Published"),
//         }
//     }
// }

// impl From<DeviceRequestStatus> for i16 {
//     fn from(value: DeviceRequestStatus) -> Self {
//         (value as u8).into()
//     }
// }

// impl TryFrom<i16> for DeviceRequestStatus {
//     type Error = String;

//     fn try_from(value: i16) -> Result<Self, Self::Error> {
//         match value {
//             0 => Ok(DeviceRequestStatus::Received),
//             1 => Ok(DeviceRequestStatus::Published),
//             _ => Err(format!("unrecognized status value {value}")),
//         }
//     }
// }

// impl FromSql<SmallInt, Sqlite> for DeviceRequestStatus {
//     fn from_sql(bytes: <Sqlite as Backend>::RawValue<'_>) -> diesel::deserialize::Result<Self> {
//         let value = i16::from_sql(bytes)?;

//         Self::try_from(value).map_err(Into::into)
//     }
// }

// impl ToSql<SmallInt, Sqlite> for DeviceRequestStatus {
//     fn to_sql<'b>(
//         &'b self,
//         out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
//     ) -> diesel::serialize::Result {
//         let val = i16::from(*self);

//         out.set_value(i32::from(val));

//         Ok(IsNull::No)
//     }
// }

// #[cfg(test)]
// mod tests {
//     use pretty_assertions::assert_eq;

//     use super::DeviceRequestStatus;

//     #[test]
//     fn should_convert_status() {
//         let variants = [
//             DeviceRequestStatus::Received,
//             DeviceRequestStatus::Published,
//         ];

//         for exp in variants {
//             let val = i16::from(exp);

//             let status = DeviceRequestStatus::try_from(val).unwrap();

//             assert_eq!(status, exp);
//         }
//     }
// }
