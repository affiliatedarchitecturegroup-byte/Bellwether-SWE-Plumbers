"""
AI Dispatch Service
Optimizes technician assignment based on skills, location, availability, and performance
"""

from typing import List, Dict, Any
import asyncio
from datetime import datetime
import logging

logger = logging.getLogger(__name__)

class DispatchService:
    def __init__(self):
        # Initialize ML models, databases, etc.
        pass

    async def dispatch_technician(self, job_data: Dict[str, Any]) -> Dict[str, Any]:
        """
        AI-powered technician dispatch algorithm

        Factors considered:
        - Technician skills matching job requirements
        - Geographic proximity to job site
        - Current availability and workload
        - Historical performance metrics
        - Travel time and cost optimization
        """
        try:
            # Extract job requirements
            required_skills = job_data.get("required_skills", [])
            location = job_data.get("location", {})
            urgency = job_data.get("urgency", "normal")
            scheduled_time = job_data.get("scheduled_time")

            # Mock AI dispatch logic (replace with actual ML model)
            candidates = await self._find_candidate_technicians(required_skills, location)

            if not candidates:
                return {
                    "status": "no_candidates",
                    "message": "No suitable technicians found for this job"
                }

            # Score and rank candidates
            scored_candidates = await self._score_candidates(candidates, job_data)

            # Select optimal technician
            selected_technician = scored_candidates[0] if scored_candidates else None

            if selected_technician:
                return {
                    "status": "assigned",
                    "technician_id": selected_technician["id"],
                    "technician_name": selected_technician["name"],
                    "confidence_score": selected_technician["score"],
                    "estimated_arrival": selected_technician.get("eta"),
                    "reasoning": selected_technician.get("reasoning", [])
                }
            else:
                return {
                    "status": "pending",
                    "message": "Job queued for manual assignment"
                }

        except Exception as e:
            logger.error(f"Dispatch failed: {str(e)}")
            raise

    async def _find_candidate_technicians(self, skills: List[str], location: Dict[str, float]) -> List[Dict[str, Any]]:
        """
        Find technicians with matching skills and reasonable proximity
        """
        # Mock implementation - replace with actual database queries
        mock_technicians = [
            {
                "id": "tech-001",
                "name": "John Smith",
                "skills": ["plumbing", "leak_repair", "pipe_fitting"],
                "location": {"lat": -26.2041, "lng": 28.0473},  # Johannesburg
                "availability": "available",
                "rating": 4.8,
                "active_jobs": 1
            },
            {
                "id": "tech-002",
                "name": "Sarah Johnson",
                "skills": ["electrical", "plumbing", "drainage"],
                "location": {"lat": -26.1952, "lng": 28.0348},  # Near Johannesburg
                "availability": "available",
                "rating": 4.9,
                "active_jobs": 0
            }
        ]

        candidates = []
        for tech in mock_technicians:
            # Check skill match
            skill_match = len(set(skills) & set(tech["skills"])) / len(skills) if skills else 1.0

            if skill_match >= 0.5:  # At least 50% skill match
                candidates.append(tech)

        return candidates

    async def _score_candidates(self, candidates: List[Dict[str, Any]], job_data: Dict[str, Any]) -> List[Dict[str, Any]]:
        """
        Score candidates based on multiple factors
        """
        scored = []

        for candidate in candidates:
            score = 0.0
            reasoning = []

            # Skill match (30%)
            required_skills = job_data.get("required_skills", [])
            skill_match = len(set(required_skills) & set(candidate["skills"])) / len(required_skills) if required_skills else 1.0
            score += skill_match * 0.3
            reasoning.append(f"Skill match: {skill_match:.1%}")

            # Availability (25%)
            if candidate["availability"] == "available":
                availability_score = 1.0 - (candidate["active_jobs"] * 0.2)  # Penalize heavy workload
                score += min(availability_score, 1.0) * 0.25
                reasoning.append(f"Availability: {availability_score:.1%}")

            # Rating (20%)
            rating_score = candidate["rating"] / 5.0
            score += rating_score * 0.2
            reasoning.append(f"Rating: {rating_score:.1%}")

            # Proximity (15%) - Mock distance calculation
            job_location = job_data.get("location", {})
            distance = self._calculate_distance(candidate["location"], job_location)
            proximity_score = max(0, 1.0 - (distance / 50.0))  # Better score for closer locations
            score += proximity_score * 0.15
            reasoning.append(f"Proximity: {proximity_score:.1%}")

            # Urgency bonus (10%)
            if job_data.get("urgency") == "urgent":
                score += 0.1
                reasoning.append("Urgency bonus: +10%")

            scored.append({
                **candidate,
                "score": score,
                "reasoning": reasoning
            })

        # Sort by score descending
        scored.sort(key=lambda x: x["score"], reverse=True)
        return scored

    def _calculate_distance(self, loc1: Dict[str, float], loc2: Dict[str, float]) -> float:
        """
        Calculate approximate distance between two points (in km)
        """
        # Simplified distance calculation
        lat1, lng1 = loc1.get("lat", 0), loc1.get("lng", 0)
        lat2, lng2 = loc2.get("lat", 0), loc2.get("lng", 0)

        # Euclidean distance approximation for small areas
        distance = ((lat2 - lat1) ** 2 + (lng2 - lng1) ** 2) ** 0.5 * 111  # Rough km conversion
        return distance