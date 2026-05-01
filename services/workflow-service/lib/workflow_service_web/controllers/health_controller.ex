defmodule WorkflowServiceWeb.HealthController do
  use WorkflowServiceWeb, :controller

  def health(conn, _params) do
    json(conn, %{status: "ok", service: "workflow-service", timestamp: DateTime.utc_now()})
  end
end