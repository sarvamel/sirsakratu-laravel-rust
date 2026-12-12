use laravel::db::Transaction;

/// Create the purchase, receipt, and bill tables.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sirsakratu_purchase_orders", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.big_integer("supplier_contact_id");
            table.string("outlet_key").length(191);
            table.string("status");
            table.string("currency").length(3);
            table.timestamp("ordered_at").nullable();
            table.timestamp("expected_at").nullable();
            table.text("notes").nullable();
            table.timestamps();

            table.index(["supplier_contact_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("sirsakratu_po_lines", |table| {
            table.id();
            table
                .foreign_id("po_id")
                .references("sirsakratu_purchase_orders")
                .cascade_on_delete();
            table.big_integer("item_id");
            table.big_integer("quantity");
            table.string("unit");
            table.big_integer("unit_price");
            table.big_integer("line_total");
            table.big_integer("received_quantity").default(0);
            table.timestamps();

            table.index(["po_id"]);
            table.index(["item_id"]);
        })
        .await?;

    tx.schema()
        .create("sirsakratu_receipts", |table| {
            table.id();
            table.string("key").length(191).unique();
            table
                .foreign_id("po_id")
                .references("sirsakratu_purchase_orders")
                .cascade_on_delete();
            table.string("outlet_key").length(191);
            table.timestamp("received_at");
            table.string("status");
            table.text("notes").nullable();
            table.timestamps();

            table.index(["po_id"]);
        })
        .await?;

    tx.schema()
        .create("sirsakratu_receipt_lines", |table| {
            table.id();
            table
                .foreign_id("receipt_id")
                .references("sirsakratu_receipts")
                .cascade_on_delete();
            table.big_integer("po_line_id");
            table.big_integer("item_id");
            table.big_integer("quantity");
            table.string("unit");
            table.big_integer("accepted_quantity");
            table.big_integer("rejected_quantity");
            table.big_integer("unit_cost");
            table.big_integer("movement_id").nullable();
            table.timestamp("created_at");

            table.index(["receipt_id"]);
            table.index(["po_line_id"]);
        })
        .await?;

    tx.schema()
        .create("sirsakratu_bills", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.big_integer("supplier_contact_id");
            table.big_integer("po_id").nullable();
            table.big_integer("amount");
            table.string("currency").length(3);
            table.timestamp("due_at");
            table.string("status");
            table.timestamps();

            table.index(["supplier_contact_id", "status"]);
            table.index(["po_id"]);
        })
        .await?;

    tx.schema()
        .create("sirsakratu_bill_payments", |table| {
            table.id();
            table
                .foreign_id("bill_id")
                .references("sirsakratu_bills")
                .cascade_on_delete();
            table.big_integer("amount");
            table.timestamp("paid_at");
            table.string("reference").nullable();

            table.index(["bill_id"]);
        })
        .await
}
