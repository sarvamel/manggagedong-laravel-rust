use laravel::db::Transaction;

/// Create the kitchen tables.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("manggagedong_batches", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.big_integer("recipe_id");
            table.big_integer("output_item_id");
            table.big_integer("output_quantity");
            table.string("outlet_key").length(191);
            table.string("status");
            table.timestamp("started_at").nullable();
            table.timestamp("completed_at").nullable();
            table.string("reference").nullable();
            table.timestamps();

            table.index(["status", "outlet_key"]);
            table.index(["recipe_id"]);
        })
        .await?;

    tx.schema()
        .create("manggagedong_batch_movements", |table| {
            table.id();
            table
                .foreign_id("batch_id")
                .references("manggagedong_batches")
                .cascade_on_delete();
            table.big_integer("item_id");
            table.big_integer("quantity");
            table.string("kind");
            table.big_integer("movement_id").nullable();
            table.timestamp("created_at");

            table.index(["batch_id"]);
            table.index(["item_id"]);
        })
        .await?;

    tx.schema()
        .create("manggagedong_fulfillments", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.big_integer("recipe_id");
            table.string("order_key").length(191);
            table.big_integer("order_line_id");
            table.string("outlet_key").length(191);
            table.big_integer("quantity");
            table.string("status");
            table.timestamps();

            table.index(["order_key"]);
            table.index(["status", "outlet_key"]);
        })
        .await?;

    tx.schema()
        .create("manggagedong_fulfillment_lines", |table| {
            table.id();
            table
                .foreign_id("fulfillment_id")
                .references("manggagedong_fulfillments")
                .cascade_on_delete();
            table.big_integer("item_id");
            table.big_integer("quantity");
            table.big_integer("movement_id").nullable();
            table.timestamp("created_at");

            table.index(["fulfillment_id"]);
            table.index(["item_id"]);
        })
        .await?;

    tx.schema()
        .create("manggagedong_waste", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.big_integer("item_id");
            table.big_integer("quantity");
            table.string("outlet_key").length(191);
            table.string("reason");
            table.string("reference").nullable();
            table.big_integer("movement_id").nullable();
            table.timestamp("created_at");

            table.index(["outlet_key", "reason"]);
            table.index(["item_id"]);
        })
        .await
}
