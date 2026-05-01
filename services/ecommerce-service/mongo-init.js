// Ecommerce Service MongoDB Initialization
// Run this script to initialize MongoDB collections and indexes

// Switch to ecommerce database
db = db.getSiblingDB('ecommerce_dev');

// Create collections
db.createCollection('products');
db.createCollection('carts');
db.createCollection('orders');

// Products collection indexes
db.products.createIndex({ "sku": 1 }, { unique: true });
db.products.createIndex({ "name": "text", "description": "text" });
db.products.createIndex({ "category": 1 });
db.products.createIndex({ "brand": 1 });
db.products.createIndex({ "price": 1 });
db.products.createIndex({ "tags": 1 });
db.products.createIndex({ "isActive": 1 });
db.products.createIndex({ "isFeatured": 1 });
db.products.createIndex({ "inventory.available": 1 });

// Carts collection indexes
db.carts.createIndex({ "userId": 1 });
db.carts.createIndex({ "createdAt": 1 }, { expireAfterSeconds: 604800 }); // 7 days

// Orders collection indexes
db.orders.createIndex({ "orderNumber": 1 }, { unique: true });
db.orders.createIndex({ "userId": 1 });
db.orders.createIndex({ "status": 1 });
db.orders.createIndex({ "createdAt": -1 });

// Insert sample product
db.products.insertOne({
  "sku": "SAMPLE-001",
  "name": "Sample Plumbing Product",
  "description": "This is a sample product for testing",
  "category": "Test Category",
  "brand": "Bellwether",
  "price": 99.99,
  "images": [],
  "inventory": {
    "quantity": 100,
    "reserved": 0,
    "available": 100,
    "lowStockThreshold": 10,
    "trackInventory": true
  },
  "tags": ["sample", "test"],
  "isActive": true,
  "isFeatured": false,
  "createdAt": new Date(),
  "updatedAt": new Date()
});

print("MongoDB ecommerce database initialized successfully");