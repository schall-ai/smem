"""Independent productive SMEM validator. No SDK imports or execution authority."""
from .api import validate,describe,PROFILES,EXIT
from .base import Limits
__all__=['validate','describe','PROFILES','EXIT','Limits']
