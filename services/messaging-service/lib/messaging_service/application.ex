defmodule MessagingService.Application do
  use Application

  @impl true
  def start(_type, _args) do
    children = [
      MessagingServiceWeb.Telemetry,
      MessagingService.Repo,
      {Phoenix.PubSub, name: MessagingService.PubSub},
      {Finch, name: MessagingService.Finch},
      MessagingServiceWeb.Endpoint
    ]

    opts = [strategy: :one_for_one, name: MessagingService.Supervisor]
    Supervisor.start_link(children, opts)
  end

  @impl true
  def config_change(changed, _new, removed) do
    MessagingServiceWeb.Endpoint.config_change(changed, removed)
    :ok
  end
end