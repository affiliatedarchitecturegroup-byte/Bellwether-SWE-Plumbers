from fastapi import FastAPI, HTTPException
from fastapi.middleware.cors import CORSMiddleware
import uvicorn
import os
from dotenv import load_dotenv

# Load environment variables
load_dotenv()

# Import services
from services.dispatch_service import DispatchService
from services.search_service import SearchService
from services.quote_service import QuoteService
from services.maintenance_service import MaintenanceService
from services.vision_service import VisionService
from services.compliance_service import ComplianceService

# Create FastAPI app
app = FastAPI(
    title="Bellwether SWE AI Service",
    description="AI-powered services for Bellwether SWE Plumbers platform",
    version="0.1.0",
)

# CORS middleware
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],  # Configure appropriately for production
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Initialize services
dispatch_service = DispatchService()
search_service = SearchService()
quote_service = QuoteService()
maintenance_service = MaintenanceService()
vision_service = VisionService()
compliance_service = ComplianceService()

@app.get("/health")
async def health_check():
    """Health check endpoint"""
    return {
        "status": "healthy",
        "service": "ai-service",
        "version": "0.1.0"
    }

@app.post("/api/v1/ai/dispatch")
async def ai_dispatch(job_data: dict):
    """
    AI-powered technician dispatch
    Assigns optimal technician based on skills, location, availability
    """
    try:
        result = await dispatch_service.dispatch_technician(job_data)
        return {"dispatch": result}
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Dispatch failed: {str(e)}")

@app.post("/api/v1/ai/search")
async def ai_search(query: dict):
    """
    Natural language product search with vector embeddings
    """
    try:
        results = await search_service.semantic_search(query)
        return {"results": results}
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Search failed: {str(e)}")

@app.post("/api/v1/ai/quote")
async def ai_quote_generation(quote_request: dict):
    """
    LLM-powered quote generation from scope descriptions
    """
    try:
        quote = await quote_service.generate_quote(quote_request)
        return {"quote": quote}
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Quote generation failed: {str(e)}")

@app.post("/api/v1/ai/maintenance")
async def ai_predictive_maintenance(asset_data: dict):
    """
    Predictive maintenance analysis
    """
    try:
        predictions = await maintenance_service.predict_failures(asset_data)
        return {"predictions": predictions}
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Maintenance prediction failed: {str(e)}")

@app.post("/api/v1/ai/vision/analyze")
async def ai_vision_analysis(image_data: dict):
    """
    Computer vision analysis of site photos
    """
    try:
        analysis = await vision_service.analyze_image(image_data)
        return {"analysis": analysis}
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Vision analysis failed: {str(e)}")

@app.post("/api/v1/ai/compliance/generate")
async def ai_compliance_generation(job_data: dict):
    """
    Generate compliance documents using AI
    """
    try:
        document = await compliance_service.generate_document(job_data)
        return {"document": document}
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Document generation failed: {str(e)}")

if __name__ == "__main__":
    port = int(os.getenv("PORT", "8089"))
    uvicorn.run(
        "main:app",
        host="0.0.0.0",
        port=port,
        reload=os.getenv("ENV") == "development"
    )