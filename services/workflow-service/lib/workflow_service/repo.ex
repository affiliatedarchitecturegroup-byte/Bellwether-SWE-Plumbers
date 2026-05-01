defmodule WorkflowService.Repo do
  use Ecto.Repo,
    otp_app: :workflow_service,
    adapter: Ecto.Adapters.Postgres
end