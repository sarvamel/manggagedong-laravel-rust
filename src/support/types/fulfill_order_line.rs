/// A request to consume a recipe for one order line.
pub struct FulfillOrderLine {
    /// The stable fulfillment key.
    pub key: String,
    /// The recipe version to use.
    pub recipe_id: i64,
    /// The order key.
    pub order_key: String,
    /// The order line ID.
    pub order_line_id: i64,
    /// The outlet that sold the line.
    pub outlet_key: String,
    /// The number of recipe outputs.
    pub quantity: i64,
}

impl FulfillOrderLine {
    /// A fulfillment for `quantity` recipe outputs.
    pub fn new(
        key: impl Into<String>,
        recipe_id: i64,
        order_key: impl Into<String>,
        order_line_id: i64,
        outlet_key: impl Into<String>,
        quantity: i64,
    ) -> Self {
        Self {
            key: key.into(),
            recipe_id,
            order_key: order_key.into(),
            order_line_id,
            outlet_key: outlet_key.into(),
            quantity,
        }
    }
}
