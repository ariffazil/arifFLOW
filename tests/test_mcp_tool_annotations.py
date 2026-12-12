"""Verify all 8 arifFlow FastMCP tools declare truthful MCP ToolAnnotations."""

from __future__ import annotations

import asyncio
import importlib.util
from pathlib import Path

_MCP_PATH = Path(__file__).resolve().parent.parent / "mcp" / "arifflow_mcp_fastmcp.py"


def _load_mcp_module():
    spec = importlib.util.spec_from_file_location("arifflow_mcp_fastmcp", _MCP_PATH)
    assert spec and spec.loader
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def test_all_8_tools_have_truthful_annotations():
    mod = _load_mcp_module()
    tools = asyncio.run(mod.mcp.list_tools())
    by_name = {t.name: t for t in tools}

    expected_readonly = {
        "flow_health",
        "flow_entity_report",
        "flow_fq_g",
        "flow_consequences",
        "flow_scar_policies",
        "flow_gov_events",
        "flow_lineage",
    }
    expected_mutating = {"flow_ingest"}
    assert set(by_name) == (expected_readonly | expected_mutating)

    for name in expected_readonly:
        ann = by_name[name].annotations
        assert ann is not None, f"{name} missing annotations"
        assert ann.readOnlyHint is True, f"{name} must be readOnlyHint=True"
        assert ann.destructiveHint is False, f"{name} must be destructiveHint=False"

    ingest_ann = by_name["flow_ingest"].annotations
    assert ingest_ann is not None, "flow_ingest missing annotations"
    assert ingest_ann.readOnlyHint is False
    assert ingest_ann.destructiveHint is False
    assert ingest_ann.idempotentHint is False
