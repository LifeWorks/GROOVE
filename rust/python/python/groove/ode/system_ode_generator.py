"""Use the reference object types and graph conventions without object translation."""
from groove.compat import reference

reference()
from ionerdss.ode.system_ode_generator import (
    ReactionSystem, SimpleReaction, generate_ode_model_from_system,
)

__all__ = ["ReactionSystem", "SimpleReaction", "generate_ode_model_from_system"]
