defmodule MessagingServiceWeb.HealthController do
  use MessagingServiceWeb, :controller

  def health(conn, _params) do
    json(conn, %{status: "ok", service: "messaging-service", timestamp: DateTime.utc_now()})
  end
end