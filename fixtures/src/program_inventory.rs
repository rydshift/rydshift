use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone)]
struct Product {
    sku: String,
    name: String,
    price_cents: u64,
    quantity: u32,
}

#[derive(Debug, Clone)]
struct OrderLine {
    sku: String,
    quantity: u32,
}

#[derive(Debug)]
struct ReceiptLine {
    name: String,
    quantity: u32,
    subtotal_cents: u64,
}

#[derive(Debug)]
struct Receipt {
    number: u32,
    lines: Vec<ReceiptLine>,
    total_cents: u64,
}

#[derive(Debug, Clone)]
enum InventoryError {
    DuplicateSku(String),
    UnknownSku(String),
    InsufficientStock {
        sku: String,
        requested: u32,
        available: u32,
    },
    EmptyOrder,
}

impl fmt::Display for InventoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateSku(sku) => write!(formatter, "duplicate SKU {sku}"),
            Self::UnknownSku(sku) => write!(formatter, "unknown SKU {sku}"),
            Self::InsufficientStock {
                sku,
                requested,
                available,
            } => write!(
                formatter,
                "insufficient stock for {sku}: requested {requested}, available {available}"
            ),
            Self::EmptyOrder => write!(formatter, "order contains no items"),
        }
    }
}

impl Error for InventoryError {}

#[derive(Debug)]
enum AppError {
    Inventory(InventoryError),
    InvalidInput(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inventory(error) => write!(formatter, "inventory error: {error}"),
            Self::InvalidInput(message) => write!(formatter, "invalid input: {message}"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Inventory(error) => Some(error),
            Self::InvalidInput(_) => None,
        }
    }
}

impl From<InventoryError> for AppError {
    fn from(error: InventoryError) -> Self {
        Self::Inventory(error)
    }
}

#[derive(Debug)]
struct Inventory {
    products: HashMap<String, Product>,
    orders: Vec<Receipt>,
    units_sold: BTreeMap<String, u32>,
    next_order: u32,
}

impl Inventory {
    fn new() -> Self {
        Self {
            products: HashMap::new(),
            orders: Vec::new(),
            units_sold: BTreeMap::new(),
            next_order: 1001,
        }
    }

    fn add_product(&mut self, product: Product) -> Result<(), InventoryError> {
        if self.products.contains_key(&product.sku) {
            return Err(InventoryError::DuplicateSku(product.sku));
        }
        self.products.insert(product.sku.clone(), product);
        Ok(())
    }

    fn place_order(&mut self, lines: Vec<OrderLine>) -> Result<&Receipt, InventoryError> {
        if lines.is_empty() {
            return Err(InventoryError::EmptyOrder);
        }
        for line in &lines {
            let product = self
                .products
                .get(&line.sku)
                .ok_or_else(|| InventoryError::UnknownSku(line.sku.clone()))?;
            if product.quantity < line.quantity {
                return Err(InventoryError::InsufficientStock {
                    sku: line.sku.clone(),
                    requested: line.quantity,
                    available: product.quantity,
                });
            }
        }

        let mut receipt_lines = Vec::new();
        let mut total_cents = 0;
        for line in lines {
            let product = self
                .products
                .get_mut(&line.sku)
                .ok_or_else(|| InventoryError::UnknownSku(line.sku.clone()))?;
            product.quantity -= line.quantity;
            let subtotal_cents = product.price_cents * u64::from(line.quantity);
            total_cents += subtotal_cents;
            *self.units_sold.entry(line.sku).or_default() += line.quantity;
            receipt_lines.push(ReceiptLine {
                name: product.name.clone(),
                quantity: line.quantity,
                subtotal_cents,
            });
        }
        receipt_lines.sort_by(|left, right| {
            left.name
                .cmp(&right.name)
                .then_with(|| left.quantity.cmp(&right.quantity))
        });
        let receipt = Receipt {
            number: self.next_order,
            lines: receipt_lines,
            total_cents,
        };
        self.next_order += 1;
        self.orders.push(receipt);
        Ok(self.orders.last().expect("the receipt was just appended"))
    }

    fn restock_report(&self) -> Vec<&Product> {
        let mut products: Vec<&Product> = self.products.values().collect();
        products.sort_by_key(|product| (product.quantity, product.sku.as_str()));
        products
    }

    fn best_sellers(&self) -> Vec<(&str, u32)> {
        let mut sold: Vec<(&str, u32)> = self
            .units_sold
            .iter()
            .map(|(sku, quantity)| (sku.as_str(), *quantity))
            .collect();
        sold.sort_by_key(|(sku, quantity)| (Reverse(*quantity), *sku));
        sold
    }
}

fn parse_order(source: &str) -> Result<Vec<OrderLine>, Box<dyn Error>> {
    let mut lines = Vec::new();
    for field in source.split(',') {
        let (sku, quantity) = field
            .trim()
            .split_once(':')
            .ok_or_else(|| AppError::InvalidInput(field.trim().to_owned()))?;
        lines.push(OrderLine {
            sku: sku.trim().to_owned(),
            quantity: quantity.trim().parse::<u32>()?,
        });
    }
    Ok(lines)
}

fn import_and_place(inventory: &mut Inventory, source: &str) -> Result<u64, Box<dyn Error>> {
    let lines = parse_order(source)?;
    let receipt = inventory.place_order(lines).map_err(AppError::from)?;
    Ok(receipt.total_cents)
}

fn dollars(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

pub fn main() {
    let mut inventory = Inventory::new();
    for product in [
        Product {
            sku: "PEN".to_owned(),
            name: "Blue pen".to_owned(),
            price_cents: 125,
            quantity: 20,
        },
        Product {
            sku: "BOOK".to_owned(),
            name: "Notebook".to_owned(),
            price_cents: 450,
            quantity: 8,
        },
        Product {
            sku: "BAG".to_owned(),
            name: "Canvas bag".to_owned(),
            price_cents: 1299,
            quantity: 3,
        },
    ] {
        println!("add {:?}", inventory.add_product(product));
    }

    println!(
        "first total {:?}",
        import_and_place(&mut inventory, "PEN:3, BOOK:2")
    );
    println!(
        "second total {:?}",
        import_and_place(&mut inventory, "BAG:1,PEN:2")
    );
    println!("bad quantity {:?}", parse_order("PEN:many").map(|_| ()));
    println!("missing {:?}", import_and_place(&mut inventory, "TAPE:1"));
    println!("too many {:?}", import_and_place(&mut inventory, "BAG:9"));

    for receipt in &inventory.orders {
        println!(
            "order {} total {}",
            receipt.number,
            dollars(receipt.total_cents)
        );
        for line in &receipt.lines {
            println!(
                "  {} x{} {}",
                line.name,
                line.quantity,
                dollars(line.subtotal_cents)
            );
        }
    }
    for product in inventory.restock_report() {
        println!("stock {} {}", product.sku, product.quantity);
    }
    println!("best sellers {:?}", inventory.best_sellers());

    let by_price = |left: &&Product, right: &&Product| -> Ordering {
        left.price_cents
            .cmp(&right.price_cents)
            .then_with(|| left.sku.cmp(&right.sku))
    };
    let mut catalog: Vec<&Product> = inventory.products.values().collect();
    catalog.sort_by(by_price);
    println!(
        "prices {:?}",
        catalog
            .iter()
            .map(|product| (&product.sku, product.price_cents))
            .collect::<Vec<_>>()
    );
}

pub fn panic_case_duplicate_sku() {
    let mut inventory = Inventory::new();
    let product = Product {
        sku: "ONE".to_owned(),
        name: "First".to_owned(),
        price_cents: 100,
        quantity: 1,
    };
    inventory.add_product(product.clone()).unwrap();
    let error = inventory.add_product(product).unwrap_err();
    panic!("{error}");
}
