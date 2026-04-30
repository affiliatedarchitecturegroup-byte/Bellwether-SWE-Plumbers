package sms

import (
	"fmt"
)

type SMSConfig struct {
	TwilioSID   string
	TwilioToken string
	TwilioFrom  string
}

type SMSService struct {
	config SMSConfig
}

func NewSMSService(config SMSConfig) *SMSService {
	return &SMSService{config: config}
}

func (s *SMSService) SendSMS(to, message string) error {
	// TODO: Implement actual Twilio integration
	// For now, just log the SMS
	fmt.Printf("SMS would be sent to %s: %s\n", to, message)
	return nil
}

func (s *SMSService) SendBulkSMS(recipients []string, message string) error {
	for _, recipient := range recipients {
		if err := s.SendSMS(recipient, message); err != nil {
			return fmt.Errorf("failed to send SMS to %s: %w", recipient, err)
		}
	}
	return nil
}