"""
AI Search Service
Natural language product search using vector embeddings and semantic similarity
"""

from typing import List, Dict, Any
import asyncio
from sentence_transformers import SentenceTransformer
import numpy as np
import logging

logger = logging.getLogger(__name__)

class SearchService:
    def __init__(self):
        # Initialize sentence transformer model
        try:
            self.model = SentenceTransformer('all-MiniLM-L6-v2')
            self.product_index = {}  # Mock product database
            self._load_product_index()
        except Exception as e:
            logger.warning(f"Could not initialize ML model: {e}")
            self.model = None

    def _load_product_index(self):
        """
        Load product catalog for semantic search
        In production, this would load from database/cache
        """
        # Mock product data
        self.product_index = {
            "vectors": [],
            "products": [],
            "metadata": {}
        }

        mock_products = [
            {
                "id": "prod-001",
                "sku": "BSP-PVC-PIPE-20MM",
                "name": "PVC Pressure Pipe 20mm",
                "description": "High-quality PVC pressure pipe for plumbing applications",
                "category": "Pipes & Fittings",
                "brand": "Bellwether Plumbing"
            },
            {
                "id": "prod-002",
                "sku": "BSP-COPPER-PIPE-15MM",
                "name": "Copper Pipe 15mm",
                "description": "Type L copper pipe for water supply systems",
                "category": "Pipes & Fittings",
                "brand": "CopperMaster"
            },
            {
                "id": "prod-003",
                "sku": "BSP-TAP-MIXER-KITCHEN",
                "name": "Kitchen Mixer Tap",
                "description": "Brass kitchen mixer tap with ceramic cartridge",
                "category": "Taps & Mixers",
                "brand": "AquaFlow"
            }
        ]

        if self.model:
            # Generate embeddings for products
            texts = [f"{p['name']} {p['description']} {p['category']} {p['brand']}" for p in mock_products]
            vectors = self.model.encode(texts, convert_to_tensor=False)
            self.product_index["vectors"] = vectors.tolist()
            self.product_index["products"] = mock_products

    async def semantic_search(self, query: Dict[str, Any]) -> Dict[str, Any]:
        """
        Perform semantic search on product catalog
        """
        try:
            search_query = query.get("query", "")
            limit = query.get("limit", 10)
            category_filter = query.get("category")

            if not self.model or not self.product_index["vectors"]:
                # Fallback to basic text search
                return await self._fallback_search(search_query, limit, category_filter)

            # Generate query embedding
            query_vector = self.model.encode([search_query], convert_to_tensor=False)[0]

            # Calculate similarities
            vectors = np.array(self.product_index["vectors"])
            similarities = np.dot(vectors, query_vector) / (
                np.linalg.norm(vectors, axis=1) * np.linalg.norm(query_vector)
            )

            # Get top results
            top_indices = np.argsort(similarities)[::-1][:limit]
            results = []

            for idx in top_indices:
                product = self.product_index["products"][idx]
                similarity_score = float(similarities[idx])

                # Apply category filter if specified
                if category_filter and product["category"] != category_filter:
                    continue

                results.append({
                    "product": product,
                    "score": similarity_score,
                    "relevance": self._interpret_score(similarity_score)
                })

            return {
                "query": search_query,
                "total_results": len(results),
                "results": results,
                "search_type": "semantic"
            }

        except Exception as e:
            logger.error(f"Semantic search failed: {str(e)}")
            # Fallback to basic search
            return await self._fallback_search(query.get("query", ""), query.get("limit", 10), query.get("category"))

    async def _fallback_search(self, query: str, limit: int, category_filter: str = None) -> Dict[str, Any]:
        """
        Basic text search fallback
        """
        query_lower = query.lower()
        results = []

        for product in self.product_index["products"]:
            # Simple text matching
            searchable_text = f"{product['name']} {product['description']} {product['category']} {product['brand']}".lower()

            if query_lower in searchable_text:
                # Apply category filter
                if category_filter and product["category"] != category_filter:
                    continue

                results.append({
                    "product": product,
                    "score": 0.8,  # Fixed score for fallback
                    "relevance": "good_match"
                })

                if len(results) >= limit:
                    break

        return {
            "query": query,
            "total_results": len(results),
            "results": results,
            "search_type": "fallback_text"
        }

    def _interpret_score(self, score: float) -> str:
        """
        Interpret semantic similarity score
        """
        if score >= 0.8:
            return "excellent_match"
        elif score >= 0.6:
            return "good_match"
        elif score >= 0.4:
            return "fair_match"
        else:
            return "poor_match"