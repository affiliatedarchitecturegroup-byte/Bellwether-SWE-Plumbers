# Ecommerce Service

Bellwether SWE Plumbers ecommerce microservice for product catalog, shopping cart, and order management.

## Overview

The ecommerce service handles the Bellwether SWE Store platform, managing 15,000+ SKUs with hybrid drop-shipping and warehouse fulfillment. Built with TypeScript and Express, it uses MongoDB for flexible product data and provides RESTful APIs for catalog management, cart operations, and order processing.

## Architecture

- **Language**: TypeScript/Node.js
- **Framework**: Express.js
- **Database**: MongoDB (ecommerce_db)
- **ORM**: Mongoose
- **Validation**: Joi schemas
- **Logging**: Winston

## Features

- Product catalog with variants and specifications
- Inventory management and stock tracking
- Category and brand organization
- Full-text search and filtering
- Shopping cart functionality (planned)
- Order processing (planned)
- Pricing tiers (Retail, Trade, Corporate, Staff)
- SEO optimization fields

## Customer Pricing Tiers

| Tier | Description | Features |
|------|-------------|----------|
| **Retail** | General public | Standard pricing, guest checkout |
| **Trade** | Verified contractors | 15-25% discount, bulk ordering |
| **Corporate** | Business accounts | 20-35% discount, PO invoicing |
| **Staff** | Internal employees | 40% discount, staff portal |

## API Endpoints

### Products

- `GET /api/v1/products` - List/search products with filtering
- `POST /api/v1/products` - Create new product
- `GET /api/v1/products/:id` - Get product details
- `PUT /api/v1/products/:id` - Update product
- `DELETE /api/v1/products/:id` - Delete product

### Cart (Planned)

- `GET /api/v1/cart` - Get user's cart
- `POST /api/v1/cart` - Add item to cart
- `PUT /api/v1/cart/:itemId` - Update cart item
- `DELETE /api/v1/cart/:itemId` - Remove from cart

### Orders (Planned)

- `GET /api/v1/orders` - List user orders
- `POST /api/v1/orders` - Create order
- `GET /api/v1/orders/:id` - Get order details

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | 8083 | Service port |
| `MONGODB_URL` | mongodb://bellwether:bellwether123@localhost:27017/ecommerce_dev | MongoDB connection |
| `NODE_ENV` | development | Environment |
| `LOG_LEVEL` | info | Logging level |
| `ALLOWED_ORIGINS` | http://localhost:3000 | CORS allowed origins |

## Development

```bash
# Install dependencies
pnpm nx deps ecommerce-service

# Run service
pnpm nx serve ecommerce-service

# Run tests
pnpm nx test ecommerce-service

# Lint code
pnpm nx lint ecommerce-service
```

## Database Schema

### Products Collection

```javascript
{
  _id: ObjectId,
  sku: "BSP-PVC-PIPE-20MM",           // Unique stock keeping unit
  name: "PVC Pressure Pipe 20mm",
  description: "High-quality PVC pressure pipe for plumbing applications",
  category: "Pipes & Fittings",
  subcategory: "PVC Pipes",
  brand: "Bellwether Plumbing",
  price: 45.99,
  compareAtPrice: 55.99,               // Optional sale pricing
  costPrice: 25.50,                    // Internal cost
  images: ["https://..."],
  specifications: {
    diameter: "20mm",
    length: "3m",
    pressure_rating: "16 bar",
    material: "PVC-U"
  },
  variants: [{
    name: "3m Length",
    sku: "BSP-PVC-PIPE-20MM-3M",
    price: 45.99,
    inventory: {
      quantity: 150,
      reserved: 5,
      available: 145,
      lowStockThreshold: 10,
      trackInventory: true
    },
    attributes: { length: "3m" },
    isActive: true
  }],
  inventory: {
    quantity: 150,
    reserved: 5,
    available: 145,
    lowStockThreshold: 10,
    trackInventory: true
  },
  tags: ["pvc", "pipe", "pressure"],
  isActive: true,
  isFeatured: false,
  seoTitle: "PVC Pressure Pipe 20mm - Bellwether Plumbing",
  seoDescription: "Buy high-quality PVC pressure pipe 20mm online...",
  weightKg: 2.5,
  dimensions: {
    length: 3000,
    width: 20,
    height: 20,
    unit: "mm"
  },
  createdAt: ISODate,
  updatedAt: ISODate
}
```

## Product Categories (Target: 15,000 SKUs)

| Category | SKUs | Description |
|----------|------|-------------|
| Pipes & Fittings | 3,200 | PVC, HDPE, Copper, PPR, Stainless |
| Taps & Mixers | 1,800 | Basin, bath, kitchen, shower |
| Sanitaryware | 1,400 | Toilets, basins, baths |
| Showers | 900 | Enclosures, trays, heads |
| Geysers | 600 | Electric, solar, heat pump |
| Valves | 1,200 | Ball, gate, check, PRV |
| Drainage | 800 | Floor wastes, channels |
| Pumps | 700 | Circulation, pressure |
| Tools | 900 | Cutters, crimpers |
| PPE & Safety | 400 | Gloves, goggles |
| Chemicals | 350 | Descalers, solvents |
| Meters | 450 | Water meters, gauges |
| Fire Systems | 600 | Sprinklers, hydrants |
| Irrigation | 500 | Drip, sprinklers |
| Miscellaneous | 1,200 | Hangers, insulation |

## API Examples

### List Products with Filtering

```bash
GET /api/v1/products?category=Pipes%20%26%20Fittings&minPrice=10&maxPrice=100&inStock=true&page=1&limit=20&sortBy=price&sortOrder=asc
```

### Create Product

```json
POST /api/v1/products
{
  "sku": "BSP-PVC-PIPE-20MM",
  "name": "PVC Pressure Pipe 20mm",
  "description": "High-quality PVC pressure pipe for plumbing applications",
  "category": "Pipes & Fittings",
  "subcategory": "PVC Pipes",
  "brand": "Bellwether Plumbing",
  "price": 45.99,
  "inventory": {
    "quantity": 150,
    "lowStockThreshold": 10
  },
  "specifications": {
    "diameter": "20mm",
    "length": "3m",
    "pressure_rating": "16 bar",
    "material": "PVC-U"
  },
  "tags": ["pvc", "pipe", "pressure"],
  "weightKg": 2.5,
  "dimensions": {
    "length": 3000,
    "width": 20,
    "height": 20,
    "unit": "mm"
  }
}
```

## Fulfillment Strategy

### Hybrid Model
- **Drop-ship Primary**: Direct from manufacturer/supplier (70% of orders)
- **Warehouse Stock**: High-demand items and custom configurations (30%)

### Partners
- **Local**: RAM Couriers, Dawn Wing
- **National**: Fastway (Aramex)
- **International**: DHL, FedEx for imported items

## Security Features

- Input validation with Joi
- MongoDB injection prevention
- CORS configuration
- Helmet security headers
- Structured error responses
- Request logging

## Future Enhancements

- Advanced search with Meilisearch integration
- Product recommendations
- Wishlist functionality
- Product reviews and ratings
- Bulk ordering for trade accounts
- Real-time inventory updates
- Multi-currency support
- International shipping calculations